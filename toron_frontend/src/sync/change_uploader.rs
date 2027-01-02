use super::{upload_requests, CrudEntry, RefusalKind, UploadMethod, UploadOutcome, UploadRequest};
use crate::models::AccessToken;

/// Port to the backend write API: sends one request and reports the HTTP status.
#[allow(
    async_fn_in_trait,
    reason = "single-threaded; implementations are not Send"
)]
pub trait WriteApi {
    /// Sends `request` with `token` and returns the HTTP status, or `0` when the backend cannot
    /// be reached.
    async fn send(&self, request: &UploadRequest, token: &AccessToken) -> u16;
}

/// Port to the signed-in user's access token.
#[allow(
    async_fn_in_trait,
    reason = "single-threaded; implementations are not Send"
)]
pub trait TokenSource {
    /// Returns a token that is still valid, refreshing it when needed; `None` when none can be
    /// had (offline, or signed out).
    async fn valid_token(&self) -> Option<AccessToken>;

    /// Gets a new token even if the current one looks valid (the backend refused it).
    async fn refreshed_token(&self) -> Option<AccessToken>;
}

/// A change the backend refused for good.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refusal {
    pub id: String,
    pub table: String,
    pub kind: RefusalKind,
}

/// What a batch of changes came to.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UploadReport {
    /// Rows whose latest change is now on the server.
    pub uploaded: Vec<String>,
    /// Changes the backend refused for good; they must be recorded and dropped from the queue.
    pub refused: Vec<Refusal>,
}

/// The batch could not be finished now and must be tried again later.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetryLater;

/// Sends local changes to the backend write API with the user's token, refreshing the token once
/// when the backend refuses it.
#[derive(Clone, Debug)]
pub struct ChangeUploader<A, T> {
    api: A,
    tokens: T,
}

impl<A: WriteApi, T: TokenSource> ChangeUploader<A, T> {
    /// Builds an uploader on `api` and `tokens`.
    pub fn new(api: A, tokens: T) -> Self {
        Self { api, tokens }
    }

    /// Uploads `entries` in order.
    ///
    /// Returns [`RetryLater`] when the backend or the network failed, or no token is available:
    /// nothing is lost, the whole batch can be sent again (every request is idempotent).
    pub async fn upload(&self, entries: &[CrudEntry]) -> Result<UploadReport, RetryLater> {
        let mut report = UploadReport::default();
        for entry in entries {
            match self.upload_entry(entry).await? {
                None => report.uploaded.push(entry.id.clone()),
                Some(kind) => report.refused.push(Refusal {
                    id: entry.id.clone(),
                    table: entry.table.clone(),
                    kind,
                }),
            }
        }
        Ok(report)
    }

    async fn upload_entry(&self, entry: &CrudEntry) -> Result<Option<RefusalKind>, RetryLater> {
        let Ok(requests) = upload_requests(entry) else {
            return Ok(Some(RefusalKind::Invalid));
        };
        for request in &requests {
            match self.send_with_refresh(request).await? {
                UploadOutcome::Uploaded => {}
                UploadOutcome::Refused(kind) if tolerates_refusal(request, kind) => {}
                UploadOutcome::Refused(kind) if is_unknown_collection(request, kind) => {
                    return Err(RetryLater)
                }
                UploadOutcome::Refused(kind) => return Ok(Some(kind)),
                UploadOutcome::Unauthorized | UploadOutcome::RetryLater => return Err(RetryLater),
            }
        }
        Ok(None)
    }

    async fn send_with_refresh(
        &self,
        request: &UploadRequest,
    ) -> Result<UploadOutcome, RetryLater> {
        let token = self.tokens.valid_token().await.ok_or(RetryLater)?;
        let outcome = UploadOutcome::from_status(self.api.send(request, &token).await);
        if outcome != UploadOutcome::Unauthorized {
            return Ok(outcome);
        }
        let token = self.tokens.refreshed_token().await.ok_or(RetryLater)?;
        Ok(UploadOutcome::from_status(
            self.api.send(request, &token).await,
        ))
    }
}

/// A `PUT` creates what does not exist, so a missing route is the only reason not to find it: the
/// backend is older than the app and will accept the change once it is updated.
fn is_unknown_collection(request: &UploadRequest, kind: RefusalKind) -> bool {
    request.method == UploadMethod::Put && kind == RefusalKind::Missing
}

/// A `DELETE` of a record the server no longer has already did what it was asked.
fn tolerates_refusal(request: &UploadRequest, kind: RefusalKind) -> bool {
    request.method == UploadMethod::Delete && kind == RefusalKind::Missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::CrudOperation;
    use serde_json::{json, Map, Value};
    use std::cell::{Cell, RefCell};

    struct ScriptedApi {
        answers: RefCell<Vec<u16>>,
        sent: RefCell<Vec<(UploadMethod, String, String)>>,
    }

    impl ScriptedApi {
        fn new(answers: &[u16]) -> Self {
            Self {
                answers: RefCell::new(answers.iter().rev().copied().collect()),
                sent: RefCell::default(),
            }
        }
    }

    impl WriteApi for &ScriptedApi {
        async fn send(&self, request: &UploadRequest, token: &AccessToken) -> u16 {
            self.sent.borrow_mut().push((
                request.method,
                request.path.clone(),
                token.authorization_header(),
            ));
            self.answers.borrow_mut().pop().unwrap_or(200)
        }
    }

    struct FixedTokens {
        available: bool,
        refreshes: Cell<u32>,
    }

    impl TokenSource for &FixedTokens {
        async fn valid_token(&self) -> Option<AccessToken> {
            self.available.then(|| AccessToken::new("old".to_owned()))
        }

        async fn refreshed_token(&self) -> Option<AccessToken> {
            self.refreshes.set(self.refreshes.get() + 1);
            self.available.then(|| AccessToken::new("new".to_owned()))
        }
    }

    fn tokens(available: bool) -> FixedTokens {
        FixedTokens {
            available,
            refreshes: Cell::new(0),
        }
    }

    fn entry(id: &str, op: CrudOperation, table: &str, data: Value) -> CrudEntry {
        CrudEntry {
            id: id.to_owned(),
            op,
            table: table.to_owned(),
            data: data.as_object().cloned().or_else(|| Some(Map::new())),
        }
    }

    fn put_task(id: &str) -> CrudEntry {
        entry(
            id,
            CrudOperation::Put,
            "tasks",
            json!({"title": "T", "status": "todo"}),
        )
    }

    fn run(
        api: &ScriptedApi,
        tokens: &FixedTokens,
        entries: &[CrudEntry],
    ) -> Result<UploadReport, RetryLater> {
        futures::executor::block_on(ChangeUploader::new(api, tokens).upload(entries))
    }

    #[test]
    fn uploads_in_order_with_the_token() {
        let (api, tokens) = (ScriptedApi::new(&[]), tokens(true));
        let report = run(&api, &tokens, &[put_task("a"), put_task("b")]).expect("uploaded");
        assert_eq!(report.uploaded, vec!["a", "b"]);
        let sent = api.sent.borrow();
        assert_eq!(sent[0].1, "/api/tasks/a");
        assert_eq!(sent[1].1, "/api/tasks/b");
        assert_eq!(sent[0].2, "Bearer old");
    }

    #[test]
    fn refreshes_the_token_once_when_it_is_refused() {
        let (api, tokens) = (ScriptedApi::new(&[401, 200]), tokens(true));
        let report = run(&api, &tokens, &[put_task("a")]).expect("uploaded");
        assert_eq!(report.uploaded, vec!["a"]);
        assert_eq!(tokens.refreshes.get(), 1);
        assert_eq!(api.sent.borrow()[1].2, "Bearer new");
    }

    #[test]
    fn a_second_refusal_of_the_token_means_retry_later() {
        let (api, tokens) = (ScriptedApi::new(&[401, 401]), tokens(true));
        assert_eq!(run(&api, &tokens, &[put_task("a")]), Err(RetryLater));
    }

    #[test]
    fn server_failures_and_missing_tokens_mean_retry_later() {
        for answer in [0, 429, 500, 503] {
            let (api, tokens) = (ScriptedApi::new(&[answer]), tokens(true));
            assert_eq!(
                run(&api, &tokens, &[put_task("a")]),
                Err(RetryLater),
                "{answer}"
            );
        }
        let (api, tokens) = (ScriptedApi::new(&[]), tokens(false));
        assert_eq!(run(&api, &tokens, &[put_task("a")]), Err(RetryLater));
        assert!(api.sent.borrow().is_empty());
    }

    #[test]
    fn a_record_an_older_backend_cannot_create_waits_for_its_update() {
        let (api, tokens) = (ScriptedApi::new(&[404]), tokens(true));
        let plan = entry(
            "a",
            CrudOperation::Put,
            "daily_plans",
            json!({"day": "2027-01-02"}),
        );
        assert_eq!(run(&api, &tokens, &[plan]), Err(RetryLater));
    }

    #[test]
    fn an_edit_of_a_record_the_server_does_not_have_is_refused() {
        let (api, tokens) = (ScriptedApi::new(&[404]), tokens(true));
        let edit = entry("a", CrudOperation::Patch, "tasks", json!({"title": "T"}));
        let report = run(&api, &tokens, &[edit]).expect("done");
        assert_eq!(report.refused[0].kind, RefusalKind::Missing);
    }

    #[test]
    fn a_refused_change_is_reported_and_does_not_block_the_next_one() {
        let (api, tokens) = (ScriptedApi::new(&[422, 200]), tokens(true));
        let report = run(&api, &tokens, &[put_task("a"), put_task("b")]).expect("done");
        assert_eq!(
            report.refused,
            vec![Refusal {
                id: "a".to_owned(),
                table: "tasks".to_owned(),
                kind: RefusalKind::Invalid
            }]
        );
        assert_eq!(report.uploaded, vec!["b"]);
    }

    #[test]
    fn deleting_what_the_server_no_longer_has_is_done() {
        let (api, tokens) = (ScriptedApi::new(&[404]), tokens(true));
        let delete = entry(
            "a",
            CrudOperation::Patch,
            "contributions",
            json!({"deleted_at": "2026-01-31T09:30:00.000Z"}),
        );
        let report = run(&api, &tokens, &[delete]).expect("done");
        assert_eq!(report.uploaded, vec!["a"]);
        assert!(report.refused.is_empty());
    }

    #[test]
    fn a_change_the_api_cannot_express_is_refused_without_a_request() {
        let (api, tokens) = (ScriptedApi::new(&[]), tokens(true));
        let unknown = entry("a", CrudOperation::Put, "users", json!({}));
        let report = run(&api, &tokens, &[unknown]).expect("done");
        assert_eq!(report.refused.len(), 1);
        assert!(api.sent.borrow().is_empty());
    }
}
