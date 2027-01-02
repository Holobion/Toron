use super::{
    loaded_rows::LoadedRows,
    sql_reminder::{record_reminder, ShownReminderRow, SHOWN_REMINDERS_QUERY},
    ReminderRepository,
};
use crate::{
    models::{Reminder, ReminderId, Timestamp, UserId},
    storage::StorageError,
    sync::{DatabaseError, LocalDatabase, Snapshot, SqlStatement, WriteQueue, REMINDERS_TABLE},
};

/// A repository of shown reminders on the local PowerSync database, built like
/// [`super::PowerSyncTaskRepository`].
#[derive(Clone, Debug)]
pub struct PowerSyncReminderRepository {
    owner: UserId,
    snapshot: Snapshot<ReminderId>,
    writes: WriteQueue,
}

impl PowerSyncReminderRepository {
    /// Builds the repository of the reminders shown to `owner` on `snapshot` and `writes`.
    pub fn new(owner: UserId, snapshot: Snapshot<ReminderId>, writes: WriteQueue) -> Self {
        Self {
            owner,
            snapshot,
            writes,
        }
    }
}

/// Returns the query reading the shown reminders, for the watch query that refreshes the snapshot.
pub fn shown_reminders_query() -> SqlStatement {
    SqlStatement::new(SHOWN_REMINDERS_QUERY, Vec::new())
}

/// Parses the JSON rows of [`shown_reminders_query`], leaving out (and reporting) invalid rows.
///
/// Returns [`DatabaseError::InvalidRows`] when the JSON is not an array of reminder rows.
pub fn shown_reminders_from_json(json: &str) -> Result<LoadedRows<ReminderId>, DatabaseError> {
    let rows: Vec<ShownReminderRow> =
        serde_json::from_str(json).map_err(|_| DatabaseError::InvalidRows)?;
    Ok(LoadedRows::validate(REMINDERS_TABLE, rows))
}

/// Reads the shown reminders from `database`.
///
/// Returns a [`DatabaseError`] when the query fails.
pub async fn load_shown_reminders(
    database: &impl LocalDatabase,
) -> Result<LoadedRows<ReminderId>, DatabaseError> {
    shown_reminders_from_json(&database.query_json(&shown_reminders_query()).await?)
}

impl ReminderRepository for PowerSyncReminderRepository {
    fn was_shown(&self, id: ReminderId) -> bool {
        self.snapshot.contains(|shown| *shown == id)
    }

    fn record(&mut self, reminder: &Reminder, shown_at: Timestamp) -> Result<(), StorageError> {
        self.writes
            .enqueue(vec![record_reminder(&self.owner, reminder, shown_at)])?;
        self.snapshot.push(reminder.id);
        Ok(())
    }
}
