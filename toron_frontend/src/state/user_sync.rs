use crate::{models::UserId, sync::WriteQueueReceiver};

/// The background work of one signed-in user: it owns the receiving side of the write queue and
/// the shared snapshots, and runs the local database and the synchronization for as long as the
/// user's workspace is shown.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "native builds do not open a database yet")
)]
pub struct UserSync {
    pub user: UserId,
    pub receiver: WriteQueueReceiver,
}

#[cfg(not(target_arch = "wasm32"))]
impl UserSync {
    /// Native builds have no local database yet: changes stay in the snapshots.
    pub async fn run(self, _store: crate::state::TaskStore, _sessions: crate::state::SessionStore) {
        let _receiver = self.receiver;
        std::future::pending::<()>().await;
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::UserSync;
    use crate::{
        repositories::{
            contributions_query, daily_plans_query, load_contributions, load_daily_plans,
            load_shown_reminders, load_tasks, shown_reminders_query, tasks_query,
        },
        services::{current_origin, Clock, SystemClock},
        state::{SessionStore, TaskStore},
        sync::{
            sleep, Backoff, ChangeUploader, DatabaseError, HttpWriteApi, TransactionUploader,
            WebDatabase, CONTRIBUTIONS_TABLE, DAILY_PLANS_TABLE, LOCAL_SCHEMA, REMINDERS_TABLE,
            TASKS_TABLE, UPLOAD_FAILURES_TABLE,
        },
    };
    use std::{cell::RefCell, rc::Rc, time::Duration};
    use wasm_bindgen_futures::spawn_local;

    const RETRY_DELAY_MS: u32 = 5_000;
    const FIRST_UPLOAD_RETRY: Duration = Duration::from_secs(1);
    const LONGEST_UPLOAD_RETRY: Duration = Duration::from_secs(60);

    /// Where the PowerSync service is reachable from the page: `TORON_POWERSYNC_URL` when the
    /// app was built with it (development, with the service on another port), otherwise the
    /// `/powersync` path of the page's origin, which Nginx forwards to the service.
    fn powersync_endpoint() -> String {
        option_env!("TORON_POWERSYNC_URL")
            .filter(|url| !url.is_empty())
            .map_or_else(
                || format!("{}/powersync", current_origin()),
                |url| url.trim_end_matches('/').to_owned(),
            )
    }

    /// Closes the database, and so stops its synchronization, when the user's workspace goes away.
    struct CloseOnDrop(WebDatabase);

    impl Drop for CloseOnDrop {
        fn drop(&mut self) {
            let database = self.0.clone();
            spawn_local(async move {
                database.disconnect().await;
                database.close().await;
            });
        }
    }

    impl UserSync {
        /// Opens the user's local database, keeps the snapshots and the sync status in step with
        /// it, applies queued writes, and connects to the sync service. Never returns, so
        /// dropping the future stops everything.
        pub async fn run(self, store: TaskStore, sessions: SessionStore) {
            let file_name = format!("toron-{}.db", self.user.as_str());
            let database = match WebDatabase::open(&file_name, &LOCAL_SCHEMA).await {
                Ok(database) => database,
                Err(error) => {
                    store.report_database_error(error);
                    return std::future::pending().await;
                }
            };
            let _close = CloseOnDrop(database.clone());

            let applier = database.clone();
            spawn_local(async move {
                self.receiver
                    .run(
                        &applier,
                        |error| {
                            store.report_database_error(error);
                            spawn_local(reload(applier.clone(), store));
                        },
                        || {
                            store.mark_saved();
                            spawn_local(reload(applier.clone(), store));
                        },
                    )
                    .await;
            });

            let _subscriptions = [
                database.watch(
                    &tasks_query(),
                    &[TASKS_TABLE, UPLOAD_FAILURES_TABLE, "ps_crud"],
                    move |json| store.apply_task_rows(&json),
                    move |reason| store.report_database_error(DatabaseError::Rejected { reason }),
                ),
                database.watch(
                    &contributions_query(),
                    &[CONTRIBUTIONS_TABLE, UPLOAD_FAILURES_TABLE, "ps_crud"],
                    move |json| store.apply_contribution_rows(&json),
                    move |reason| store.report_database_error(DatabaseError::Rejected { reason }),
                ),
                database.watch(
                    &daily_plans_query(),
                    &[DAILY_PLANS_TABLE],
                    move |json| store.apply_daily_plan_rows(&json),
                    move |reason| store.report_database_error(DatabaseError::Rejected { reason }),
                ),
                database.watch(
                    &shown_reminders_query(),
                    &[REMINDERS_TABLE],
                    move |json| store.apply_shown_reminder_rows(&json),
                    move |reason| store.report_database_error(DatabaseError::Rejected { reason }),
                ),
                database.watch_status(move |status| store.set_connection(status)),
                database.watch_queue(move |queue| store.set_queue(queue)),
            ];

            let backoff = Rc::new(RefCell::new(Backoff::new(
                FIRST_UPLOAD_RETRY,
                LONGEST_UPLOAD_RETRY,
            )));
            let uploader = Rc::new(ChangeUploader::new(
                HttpWriteApi::for_current_origin(),
                sessions,
            ));
            let upload_database = database.clone();
            let connected = database
                .connect(
                    &powersync_endpoint(),
                    move || async move {
                        sessions
                            .valid_token()
                            .await
                            .map(|token| token.expose().to_owned())
                    },
                    move |crud_json| {
                        let (database, uploader, backoff) = (
                            upload_database.clone(),
                            Rc::clone(&uploader),
                            Rc::clone(&backoff),
                        );
                        async move {
                            TransactionUploader {
                                database: &database,
                                uploader: &uploader,
                                backoff: &backoff,
                            }
                            .upload(&crud_json, SystemClock.now(), sleep)
                            .await
                        }
                    },
                    RETRY_DELAY_MS,
                )
                .await;
            if let Err(error) = connected {
                store.report_database_error(error);
            }
            std::future::pending().await
        }
    }

    /// Reads the tables again, to drop optimistic changes the database refused and to pick up
    /// what changed meanwhile. Skipped when newer changes are still waiting to be written.
    async fn reload(database: WebDatabase, store: TaskStore) {
        if let Ok(loaded) = load_tasks(&database).await {
            if store.writes_are_applied() {
                store.replace_task_rows(loaded);
            }
        }
        if let Ok(loaded) = load_contributions(&database).await {
            if store.writes_are_applied() {
                store.replace_contribution_rows(loaded);
            }
        }
        if let Ok(loaded) = load_daily_plans(&database).await {
            if store.writes_are_applied() {
                store.replace_daily_plan_rows(loaded);
            }
        }
        if let Ok(loaded) = load_shown_reminders(&database).await {
            if store.writes_are_applied() {
                store.replace_shown_reminder_rows(loaded);
            }
        }
    }
}
