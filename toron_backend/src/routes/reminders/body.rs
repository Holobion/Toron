use serde::{Deserialize, Serialize};

use crate::{
    domain::{LocalDateTime, Reminder, TaskId, Timestamp, UserId},
    routes::fields::FieldErrors,
    services::{FieldError, ReminderDraft},
};

/// Body of `PUT /api/reminders/{id}`. `owner_id`, when sent, must be the signed-in user; without a
/// `task_id`, it is the reminder to plan the next day.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutReminderRequest {
    owner_id: Option<String>,
    task_id: Option<String>,
    due_at: Option<String>,
    shown_at: Option<String>,
}

/// A shown reminder as returned by the API.
#[derive(Debug, Serialize)]
pub struct ReminderResponse {
    id: String,
    owner_id: String,
    task_id: Option<String>,
    due_at: String,
    shown_at: String,
}

impl PutReminderRequest {
    /// Validates every field of the body, for a reminder of `owner`.
    ///
    /// Returns every invalid field.
    pub fn into_draft(self, owner: UserId) -> Result<ReminderDraft, Vec<FieldError>> {
        let mut errors = FieldErrors::default();
        errors.owner(self.owner_id.as_deref(), owner);
        let task_id = errors.optional("task_id", self.task_id.as_deref(), TaskId::parse);
        let due_at = errors.required("due_at", self.due_at.as_deref(), LocalDateTime::parse);
        let shown_at = errors.required("shown_at", self.shown_at.as_deref(), Timestamp::parse);
        let draft = (|| {
            Some(ReminderDraft {
                task_id,
                due_at: due_at?,
                shown_at: shown_at?,
            })
        })();
        errors.finish(draft)
    }
}

impl From<Reminder> for ReminderResponse {
    fn from(reminder: Reminder) -> Self {
        Self {
            id: reminder.id.to_string(),
            owner_id: reminder.owner_id.to_string(),
            task_id: reminder.task_id.map(|id| id.to_string()),
            due_at: reminder.due_at.to_string(),
            shown_at: reminder.shown_at.to_string(),
        }
    }
}
