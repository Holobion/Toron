use std::{sync::Arc, time::Duration};

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{LocalDateTime, Reminder, ReminderId, TaskId, Timestamp, UserId},
    repositories::{ReminderRepository, TaskRepository, WriteOutcome},
};

/// How long a shown reminder is kept: much longer than a device could still show it late.
const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// A shown reminder as uploaded by a client. Its owner is the authenticated user, passed
/// separately.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReminderDraft {
    pub task_id: Option<TaskId>,
    pub due_at: LocalDateTime,
    pub shown_at: Timestamp,
}

/// Records the reminders shown by the clients of a user.
#[derive(Clone)]
pub struct ReminderService {
    reminders: Arc<dyn ReminderRepository>,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl ReminderService {
    pub fn new(
        reminders: Arc<dyn ReminderRepository>,
        tasks: Arc<dyn TaskRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            reminders,
            tasks,
            clock,
        }
    }

    /// Records that the reminder `id` of `owner` was shown, and forgets their old ones. Recording
    /// it again, from another device, changes nothing for the client.
    ///
    /// Returns [`ServiceError::Validation`] when `id` is not the one derived from `owner`, the task
    /// and the moment, or when the task is not one of `owner`.
    pub async fn put(
        &self,
        owner: UserId,
        id: ReminderId,
        draft: ReminderDraft,
    ) -> Result<Reminder, ServiceError> {
        if id != ReminderId::for_moment(owner, draft.task_id, draft.due_at) {
            return Err(ServiceError::invalid(
                "due_at",
                "does not match the id of the reminder",
            ));
        }
        if let Some(task_id) = draft.task_id {
            let task = self.tasks.find(task_id).await?;
            if task.is_none_or(|task| task.owner_id != owner) {
                return Err(ServiceError::invalid(
                    "task_id",
                    "must be one of your tasks",
                ));
            }
        }
        let reminder = Reminder {
            id,
            owner_id: owner,
            task_id: draft.task_id,
            due_at: draft.due_at,
            shown_at: draft.shown_at,
        };
        match self.reminders.record(&reminder).await? {
            WriteOutcome::Applied => {
                let limit = self.clock.now().minus(KEPT_FOR);
                self.reminders.forget_before(owner, limit).await?;
                Ok(reminder)
            }
            WriteOutcome::Skipped => Err(ServiceError::Conflict(Entity::Reminder)),
        }
    }
}
