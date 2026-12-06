use super::{
    parse_crud_entries, Backoff, ChangeUploader, LocalDatabase, Refusal, SqlStatement, TokenSource,
    WriteApi,
};
use crate::models::Timestamp;
use std::{cell::RefCell, future::Future, time::Duration};

const RECORD_FAILURE: &str = "INSERT OR REPLACE INTO upload_failures \
     (id, table_name, kind, attempts, failed_at) VALUES (?, ?, ?, 1, ?)";
const CLEAR_FAILURE: &str = "DELETE FROM upload_failures WHERE id = ?";

/// The upload step of the sync connector: sends one transaction of local changes to the backend.
pub struct TransactionUploader<'a, D, A, T> {
    pub database: &'a D,
    pub uploader: &'a ChangeUploader<A, T>,
    pub backoff: &'a RefCell<Backoff>,
}

impl<D: LocalDatabase, A: WriteApi, T: TokenSource> TransactionUploader<'_, D, A, T> {
    /// Uploads the transaction `crud_json` (a JSON array of changes) at `now`.
    ///
    /// Changes the backend accepted clear any earlier failure of their row; changes it refused
    /// for good are recorded in `upload_failures` (so the row shows as failed) and then count as
    /// handled, so they do not block the queue. When the backend or the network fails, this waits
    /// with `sleep` for an exponentially growing delay, then returns `Err(())` so the caller
    /// reports the failure and the transaction is sent again.
    ///
    /// Returns `Err(())` when the transaction must be retried.
    pub async fn upload<S: Future<Output = ()>>(
        &self,
        crud_json: &str,
        now: Timestamp,
        sleep: impl Fn(Duration) -> S,
    ) -> Result<(), ()> {
        let Some(entries) = parse_crud_entries(crud_json) else {
            // A transaction that cannot be read will never be uploadable: do not block the queue.
            return Ok(());
        };
        match self.uploader.upload(&entries).await {
            Ok(report) => {
                self.backoff.borrow_mut().reset();
                self.record(&report.uploaded, &report.refused, now).await;
                Ok(())
            }
            Err(_) => {
                let delay = self.backoff.borrow_mut().next_delay();
                sleep(delay).await;
                Err(())
            }
        }
    }

    async fn record(&self, uploaded: &[String], refused: &[Refusal], now: Timestamp) {
        let failed_at = now.to_rfc3339();
        let statements: Vec<SqlStatement> = uploaded
            .iter()
            .filter(|id| !refused.iter().any(|refusal| &refusal.id == *id))
            .map(|id| SqlStatement::new(CLEAR_FAILURE, vec![id.as_str().into()]))
            .chain(refused.iter().map(|refusal| {
                SqlStatement::new(
                    RECORD_FAILURE,
                    vec![
                        refusal.id.as_str().into(),
                        refusal.table.as_str().into(),
                        refusal.kind.as_str().into(),
                        failed_at.as_str().into(),
                    ],
                )
            }))
            .collect();
        if !statements.is_empty() {
            // Best effort: losing a failure marker only hides a badge, never data.
            let _ = self.database.execute_batch(&statements).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::AccessToken,
        sync::{SqliteTestDatabase, UploadRequest},
    };
    use serde_json::json;
    use std::cell::{Cell, RefCell};

    struct StatusApi(Cell<u16>);

    impl WriteApi for &StatusApi {
        async fn send(&self, _request: &UploadRequest, _token: &AccessToken) -> u16 {
            self.0.get()
        }
    }

    struct Token;

    impl TokenSource for Token {
        async fn valid_token(&self) -> Option<AccessToken> {
            Some(AccessToken::new("t".to_owned()))
        }

        async fn refreshed_token(&self) -> Option<AccessToken> {
            self.valid_token().await
        }
    }

    const ID: &str = "11111111-1111-4111-8111-111111111111";

    fn crud() -> String {
        json!([{"id": ID, "op": "PUT", "table": "tasks", "data": {"title": "T", "status": "todo"}}])
            .to_string()
    }

    fn failures(database: &SqliteTestDatabase) -> Vec<(String, String)> {
        let rows: Vec<serde_json::Value> = futures::executor::block_on(database.query(
            &SqlStatement::new("SELECT id, kind FROM upload_failures", vec![]),
        ))
        .expect("rows");
        rows.iter()
            .map(|row| {
                (
                    row["id"].as_str().unwrap().to_owned(),
                    row["kind"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    fn upload_with(
        status: u16,
        database: &SqliteTestDatabase,
        backoff: &RefCell<Backoff>,
    ) -> (Result<(), ()>, Vec<Duration>) {
        let api = StatusApi(Cell::new(status));
        let uploader = ChangeUploader::new(&api, Token);
        let slept = RefCell::new(Vec::new());
        let result = futures::executor::block_on(
            TransactionUploader {
                database,
                uploader: &uploader,
                backoff,
            }
            .upload(&crud(), Timestamp::from_millis(1_000), |delay| {
                slept.borrow_mut().push(delay);
                async {}
            }),
        );
        (result, slept.into_inner())
    }

    #[test]
    fn a_refused_change_is_recorded_then_cleared_by_a_later_success() {
        let database = SqliteTestDatabase::open();
        let backoff = RefCell::new(Backoff::new(Duration::from_secs(1), Duration::from_secs(8)));

        let (result, slept) = upload_with(422, &database, &backoff);
        assert_eq!(result, Ok(()));
        assert!(slept.is_empty());
        assert_eq!(
            failures(&database),
            vec![(ID.to_owned(), "invalid".to_owned())]
        );

        let (result, _) = upload_with(200, &database, &backoff);
        assert_eq!(result, Ok(()));
        assert!(failures(&database).is_empty());
    }

    #[test]
    fn failures_back_off_exponentially_and_ask_for_a_retry() {
        let database = SqliteTestDatabase::open();
        let backoff = RefCell::new(Backoff::new(Duration::from_secs(1), Duration::from_secs(8)));
        let delays: Vec<Duration> = (0..3)
            .map(|_| {
                let (result, slept) = upload_with(503, &database, &backoff);
                assert_eq!(result, Err(()));
                slept[0]
            })
            .collect();
        assert_eq!(
            delays,
            vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(4)
            ]
        );
        assert!(failures(&database).is_empty(), "a retry is not a failure");

        assert_eq!(upload_with(200, &database, &backoff).0, Ok(()));
        assert_eq!(
            upload_with(503, &database, &backoff).1,
            vec![Duration::from_secs(1)]
        );
    }

    #[test]
    fn an_unreadable_transaction_does_not_block_the_queue() {
        let database = SqliteTestDatabase::open();
        let backoff = RefCell::new(Backoff::new(Duration::from_secs(1), Duration::from_secs(8)));
        let api = StatusApi(Cell::new(200));
        let uploader = ChangeUploader::new(&api, Token);
        let result = futures::executor::block_on(
            TransactionUploader {
                database: &database,
                uploader: &uploader,
                backoff: &backoff,
            }
            .upload("not json", Timestamp::from_millis(0), |_| async {}),
        );
        assert_eq!(result, Ok(()));
    }
}
