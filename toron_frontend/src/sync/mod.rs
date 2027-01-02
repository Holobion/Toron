//! Local-first synchronization with PowerSync: the local database port, its schema and SQL
//! values, and the ordered queue of local writes (see `doc/adr/0002-powersync-client.md`).
#![allow(
    unused_imports,
    reason = "the re-exports are used by the browser build and by the stories that follow"
)]
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "the local database is wired in the browser build only; native builds keep this code compiling and tested"
    )
)]

mod backoff;
mod change_uploader;
mod local_database;
mod schema;
mod snapshot;
mod sql;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod sqlite_test_database;
mod status;
mod upload_outcome;
mod upload_request;
mod upload_transaction;
#[cfg(target_arch = "wasm32")]
mod web;
mod write_queue;

pub use backoff::Backoff;
pub use change_uploader::{
    ChangeUploader, Refusal, RetryLater, TokenSource, UploadReport, WriteApi,
};
pub use local_database::LocalDatabase;
#[allow(unused_imports, reason = "the schema is used by the browser database")]
pub use schema::{
    ColumnSchema, ColumnType, LocalSchema, TableSchema, CONTRIBUTIONS_TABLE, DAILY_PLANS_TABLE,
    LOCAL_SCHEMA, REMINDERS_TABLE, TASKS_TABLE, UPLOAD_FAILURES_TABLE,
};
pub use snapshot::Snapshot;
pub use sql::{DatabaseError, SqlStatement, SqlValue};
#[cfg(all(test, not(target_arch = "wasm32")))]
pub use sqlite_test_database::SqliteTestDatabase;
pub use status::{ConnectionStatus, QueueStatus, SyncState, SyncSummary, QUEUE_STATUS_QUERY};
pub use upload_outcome::{RefusalKind, UploadOutcome};
#[cfg(test)]
pub use upload_request::CrudOperation;
pub use upload_request::{
    parse_crud_entries, upload_requests, CrudEntry, UploadMethod, UploadRequest,
};
pub use upload_transaction::TransactionUploader;
#[cfg(target_arch = "wasm32")]
pub use web::{sleep, HttpWriteApi, Subscription, WebDatabase};
pub use write_queue::{write_queue, WriteQueue, WriteQueueReceiver};
