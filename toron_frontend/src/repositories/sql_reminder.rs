use super::stored_task::InvalidRecord;
use crate::{
    models::{Reminder, ReminderId, ReminderSubject, Timestamp, UserId},
    sync::{SqlStatement, SqlValue},
};
use serde::Deserialize;

/// Reads which reminders were shown; the backend forgets the old ones.
pub const SHOWN_REMINDERS_QUERY: &str = "SELECT id FROM reminders";

/// Recording a reminder another device showed at the same time changes nothing.
const RECORD_REMINDER: &str = "INSERT INTO reminders (id, owner_id, task_id, due_at, shown_at) \
     SELECT ?, ?, ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM reminders WHERE id = ?)";

/// A row of [`SHOWN_REMINDERS_QUERY`], validated into a [`ReminderId`].
#[derive(Debug, Deserialize)]
pub struct ShownReminderRow {
    id: String,
}

impl TryFrom<ShownReminderRow> for ReminderId {
    type Error = InvalidRecord;

    /// Returns [`InvalidRecord`] when the stored id is not a UUID.
    fn try_from(row: ShownReminderRow) -> Result<Self, InvalidRecord> {
        Self::parse(&row.id).map_err(|_| InvalidRecord)
    }
}

/// Returns the statement storing that `reminder` was shown to `owner` at `shown_at`.
pub fn record_reminder(owner: &UserId, reminder: &Reminder, shown_at: Timestamp) -> SqlStatement {
    let task_id = match &reminder.subject {
        ReminderSubject::Task(id) => Some(id.to_string()),
        ReminderSubject::Planning => None,
    };
    SqlStatement::new(
        RECORD_REMINDER,
        vec![
            reminder.id.to_string().into(),
            owner.as_str().into(),
            SqlValue::from(task_id),
            reminder.due_at.to_string().into(),
            shown_at.to_rfc3339().into(),
            reminder.id.to_string().into(),
        ],
    )
}
