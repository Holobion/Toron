use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{
        LocalDate, Task, TaskChanges, TaskDescription, TaskId, TaskPriority, TaskSchedule,
        TaskStatus, TaskTitle, Timestamp, UserId,
    },
    repositories::{TaskRepository, WriteOutcome},
};

/// A complete task as uploaded by a client, before it is stored. Its owner is the
/// authenticated user, passed separately.
///
/// `schedule`, `priority`, `abandoned_at`, `carried_from`, `triaged_at` and `to_deepen_since` are `None` when
/// the client does not know them: the stored value is then kept, and a new task gets the default one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskDraft {
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub status: TaskStatus,
    pub schedule: Option<TaskSchedule>,
    pub priority: Option<TaskPriority>,
    pub abandoned_at: Option<Timestamp>,
    pub carried_from: Option<LocalDate>,
    pub triaged_at: Option<Timestamp>,
    pub to_deepen_since: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Task write use cases applied to uploaded client changes, on behalf of one user: they only
/// ever touch that user's tasks.
#[derive(Clone)]
pub struct TaskService {
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskService {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { tasks, clock }
    }

    /// Creates the task `id` for `owner`, or replaces it when it is active and belongs to
    /// `owner` (its original `created_at` is kept).
    ///
    /// Returns [`ServiceError::Validation`] when `updated_at` is before `created_at`, and
    /// [`ServiceError::Conflict`] when the id belongs to a deleted task or another owner.
    pub async fn put(
        &self,
        owner: UserId,
        id: TaskId,
        draft: TaskDraft,
    ) -> Result<Task, ServiceError> {
        let stored = self.tasks.find(id).await?;
        if stored
            .as_ref()
            .is_some_and(|task| task.is_deleted() || task.owner_id != owner)
        {
            return Err(ServiceError::Conflict(Entity::Task));
        }
        let created_at = stored
            .as_ref()
            .map_or(draft.created_at, |task| task.created_at);
        if draft.updated_at < created_at {
            return Err(ServiceError::invalid(
                "updated_at",
                "must not be earlier than created_at",
            ));
        }

        let task = Task {
            id,
            owner_id: owner,
            title: draft.title,
            description: draft.description,
            status: draft.status,
            schedule: draft
                .schedule
                .or(stored.as_ref().map(|task| task.schedule))
                .unwrap_or_default(),
            priority: draft
                .priority
                .or(stored.as_ref().map(|task| task.priority))
                .unwrap_or_default(),
            abandoned_at: draft
                .abandoned_at
                .or(stored.as_ref().and_then(|task| task.abandoned_at)),
            carried_from: draft
                .carried_from
                .or(stored.as_ref().and_then(|task| task.carried_from)),
            triaged_at: draft
                .triaged_at
                .max(stored.as_ref().and_then(|task| task.triaged_at)),
            to_deepen_since: draft
                .to_deepen_since
                .or(stored.and_then(|task| task.to_deepen_since)),
            created_at,
            updated_at: draft.updated_at,
            deleted_at: None,
        };
        match self.tasks.upsert(&task).await? {
            WriteOutcome::Applied => Ok(task),
            WriteOutcome::Skipped => Err(ServiceError::Conflict(Entity::Task)),
        }
    }

    /// Applies `changes` to the active task `id` of `owner`. Without `updated_at`, the server
    /// time is used.
    ///
    /// Returns [`ServiceError::Validation`] when nothing would change or `updated_at` is before
    /// `created_at`, and [`ServiceError::NotFound`] when `owner` has no active task with that id.
    pub async fn patch(
        &self,
        owner: UserId,
        id: TaskId,
        changes: TaskChanges,
        updated_at: Option<Timestamp>,
    ) -> Result<Task, ServiceError> {
        if changes.is_empty() {
            return Err(ServiceError::invalid(
                "body",
                "must change at least one of title, description, status, schedule, priority, abandoned_at, carried_from, triaged_at, to_deepen_since",
            ));
        }
        let stored = self
            .find_owned(owner, id)
            .await?
            .filter(|task| !task.is_deleted())
            .ok_or(ServiceError::NotFound(Entity::Task))?;
        let updated_at = updated_at.unwrap_or_else(|| self.clock.now().max(stored.created_at));
        let task = stored
            .with_changes(changes, updated_at)
            .map_err(|error| ServiceError::invalid("updated_at", error))?;
        match self.tasks.update(&task).await? {
            WriteOutcome::Applied => Ok(task),
            WriteOutcome::Skipped => Err(ServiceError::NotFound(Entity::Task)),
        }
    }

    /// Soft deletes the task `id` of `owner` and its contributions; deleting a deleted task
    /// succeeds.
    ///
    /// Returns [`ServiceError::NotFound`] when `owner` never had a task with that id.
    pub async fn delete(&self, owner: UserId, id: TaskId) -> Result<(), ServiceError> {
        let stored = self
            .find_owned(owner, id)
            .await?
            .ok_or(ServiceError::NotFound(Entity::Task))?;
        if !stored.is_deleted() {
            let deleted_at = self.clock.now().max(stored.updated_at);
            self.tasks.soft_delete(id, owner, deleted_at).await?;
        }
        Ok(())
    }

    /// Returns the task `id` when it belongs to `owner`; another user's task is reported as
    /// absent, so its existence is not revealed.
    async fn find_owned(&self, owner: UserId, id: TaskId) -> Result<Option<Task>, ServiceError> {
        Ok(self
            .tasks
            .find(id)
            .await?
            .filter(|task| task.owner_id == owner))
    }
}
