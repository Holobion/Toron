use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{
        Task, TaskChanges, TaskDescription, TaskId, TaskStatus, TaskTitle, Timestamp, UserId,
    },
    repositories::{TaskRepository, UserRepository, WriteOutcome},
};

/// A complete task as uploaded by a client, before it is stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskDraft {
    pub owner_id: UserId,
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub status: TaskStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Task write use cases applied to uploaded client changes.
#[derive(Clone)]
pub struct TaskService {
    tasks: Arc<dyn TaskRepository>,
    users: Arc<dyn UserRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskService {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        users: Arc<dyn UserRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tasks,
            users,
            clock,
        }
    }

    /// Creates the task `id`, or replaces it when it is active and has the same owner
    /// (its original `created_at` is kept). Until Phase 3, the owner is created if unknown.
    ///
    /// Returns [`ServiceError::Validation`] when `updated_at` is before `created_at`, and
    /// [`ServiceError::Conflict`] when the id belongs to a deleted task or another owner.
    pub async fn put(&self, id: TaskId, draft: TaskDraft) -> Result<Task, ServiceError> {
        let created_at = match self.tasks.find(id).await? {
            Some(stored) if stored.is_deleted() || stored.owner_id != draft.owner_id => {
                return Err(ServiceError::Conflict(Entity::Task));
            }
            Some(stored) => stored.created_at,
            None => draft.created_at,
        };
        if draft.updated_at < created_at {
            return Err(ServiceError::invalid(
                "updated_at",
                "must not be earlier than created_at",
            ));
        }
        self.users
            .ensure_exists(draft.owner_id, self.clock.now())
            .await?;

        let task = Task {
            id,
            owner_id: draft.owner_id,
            title: draft.title,
            description: draft.description,
            status: draft.status,
            created_at,
            updated_at: draft.updated_at,
            deleted_at: None,
        };
        match self.tasks.upsert(&task).await? {
            WriteOutcome::Applied => Ok(task),
            WriteOutcome::Skipped => Err(ServiceError::Conflict(Entity::Task)),
        }
    }

    /// Applies `changes` to the active task `id`. Without `updated_at`, the server time is used.
    ///
    /// Returns [`ServiceError::Validation`] when nothing would change or `updated_at` is before
    /// `created_at`, and [`ServiceError::NotFound`] when no active task has that id.
    pub async fn patch(
        &self,
        id: TaskId,
        changes: TaskChanges,
        updated_at: Option<Timestamp>,
    ) -> Result<Task, ServiceError> {
        if changes.is_empty() {
            return Err(ServiceError::invalid(
                "body",
                "must change at least one of title, description, status",
            ));
        }
        let stored = self.find_active(id).await?;
        let updated_at = updated_at.unwrap_or_else(|| self.clock.now().max(stored.created_at));
        let task = stored
            .with_changes(changes, updated_at)
            .map_err(|error| ServiceError::invalid("updated_at", error))?;
        match self.tasks.update(&task).await? {
            WriteOutcome::Applied => Ok(task),
            WriteOutcome::Skipped => Err(ServiceError::NotFound(Entity::Task)),
        }
    }

    /// Soft deletes the task `id` and its contributions; deleting a deleted task succeeds.
    ///
    /// Returns [`ServiceError::NotFound`] when no task ever had that id.
    pub async fn delete(&self, id: TaskId) -> Result<(), ServiceError> {
        let stored = self
            .tasks
            .find(id)
            .await?
            .ok_or(ServiceError::NotFound(Entity::Task))?;
        if !stored.is_deleted() {
            let deleted_at = self.clock.now().max(stored.updated_at);
            self.tasks.soft_delete(id, deleted_at).await?;
        }
        Ok(())
    }

    async fn find_active(&self, id: TaskId) -> Result<Task, ServiceError> {
        self.tasks
            .find(id)
            .await?
            .filter(|task| !task.is_deleted())
            .ok_or(ServiceError::NotFound(Entity::Task))
    }
}
