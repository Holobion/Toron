use std::sync::Arc;

use super::{Clock, Entity, ServiceError};
use crate::{
    domain::{Contribution, ContributionContent, ContributionId, TaskId, Timestamp, UserId},
    repositories::{ContributionRepository, TaskRepository, UserRepository, WriteOutcome},
};

/// A complete contribution as uploaded by a client, before it is stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContributionDraft {
    pub task_id: TaskId,
    pub owner_id: UserId,
    pub content: ContributionContent,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Contribution (activity entry) write use cases applied to uploaded client changes.
#[derive(Clone)]
pub struct ContributionService {
    contributions: Arc<dyn ContributionRepository>,
    tasks: Arc<dyn TaskRepository>,
    users: Arc<dyn UserRepository>,
    clock: Arc<dyn Clock>,
}

impl ContributionService {
    pub fn new(
        contributions: Arc<dyn ContributionRepository>,
        tasks: Arc<dyn TaskRepository>,
        users: Arc<dyn UserRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            contributions,
            tasks,
            users,
            clock,
        }
    }

    /// Creates the contribution `id` on an active task of the same owner, or replaces it when it
    /// is active and keeps its owner and task (its original `created_at` is kept).
    ///
    /// Returns [`ServiceError::Validation`] when the task is unknown, deleted or foreign, or
    /// `updated_at` is before `created_at`; [`ServiceError::Conflict`] when the id belongs to a
    /// deleted contribution or one with another owner or task.
    pub async fn put(
        &self,
        id: ContributionId,
        draft: ContributionDraft,
    ) -> Result<Contribution, ServiceError> {
        let task_is_usable = self
            .tasks
            .find(draft.task_id)
            .await?
            .is_some_and(|task| !task.is_deleted() && task.owner_id == draft.owner_id);
        if !task_is_usable {
            return Err(ServiceError::invalid(
                "task_id",
                "must reference an active task of the same owner",
            ));
        }
        let created_at = match self.contributions.find(id).await? {
            Some(stored)
                if stored.is_deleted()
                    || stored.owner_id != draft.owner_id
                    || stored.task_id != draft.task_id =>
            {
                return Err(ServiceError::Conflict(Entity::Contribution));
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

        let contribution = Contribution {
            id,
            task_id: draft.task_id,
            owner_id: draft.owner_id,
            content: draft.content,
            created_at,
            updated_at: draft.updated_at,
            deleted_at: None,
        };
        match self.contributions.upsert(&contribution).await? {
            WriteOutcome::Applied => Ok(contribution),
            WriteOutcome::Skipped => Err(ServiceError::Conflict(Entity::Contribution)),
        }
    }

    /// Replaces the content of the active contribution `id`. Without `updated_at`, the server
    /// time is used.
    ///
    /// Returns [`ServiceError::Validation`] when `updated_at` is before `created_at`, and
    /// [`ServiceError::NotFound`] when no active contribution has that id.
    pub async fn patch(
        &self,
        id: ContributionId,
        content: ContributionContent,
        updated_at: Option<Timestamp>,
    ) -> Result<Contribution, ServiceError> {
        let stored = self
            .contributions
            .find(id)
            .await?
            .filter(|contribution| !contribution.is_deleted())
            .ok_or(ServiceError::NotFound(Entity::Contribution))?;
        let updated_at = updated_at.unwrap_or_else(|| self.clock.now().max(stored.created_at));
        let contribution = stored
            .with_content(content, updated_at)
            .map_err(|error| ServiceError::invalid("updated_at", error))?;
        match self.contributions.update(&contribution).await? {
            WriteOutcome::Applied => Ok(contribution),
            WriteOutcome::Skipped => Err(ServiceError::NotFound(Entity::Contribution)),
        }
    }

    /// Soft deletes the contribution `id`; deleting a deleted contribution succeeds.
    ///
    /// Returns [`ServiceError::NotFound`] when no contribution ever had that id.
    pub async fn delete(&self, id: ContributionId) -> Result<(), ServiceError> {
        let stored = self
            .contributions
            .find(id)
            .await?
            .ok_or(ServiceError::NotFound(Entity::Contribution))?;
        if !stored.is_deleted() {
            let deleted_at = self.clock.now().max(stored.updated_at);
            self.contributions.soft_delete(id, deleted_at).await?;
        }
        Ok(())
    }
}
