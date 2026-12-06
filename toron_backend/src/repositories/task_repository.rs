use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::domain::{Task, TaskId, Timestamp, UserId};

/// Persistence of tasks.
#[async_trait]
pub trait TaskRepository: Send + Sync {
    /// Returns the task `id`, deleted or not, or `None` when it was never stored.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn find(&self, id: TaskId) -> Result<Option<Task>, RepositoryError>;

    /// Inserts `task`, or replaces the stored task with the same id when it is active and has the
    /// same owner. [`WriteOutcome::Skipped`] means a deleted or foreign task kept that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn upsert(&self, task: &Task) -> Result<WriteOutcome, RepositoryError>;

    /// Overwrites the editable fields and `updated_at` of the active task `task.id` owned by
    /// `task.owner_id`. [`WriteOutcome::Skipped`] means that owner has no active task with that
    /// id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn update(&self, task: &Task) -> Result<WriteOutcome, RepositoryError>;

    /// Soft deletes the active task `id` of `owner` and its contributions at `at`.
    /// [`WriteOutcome::Skipped`] means that owner has no active task with that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn soft_delete(
        &self,
        id: TaskId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError>;
}
