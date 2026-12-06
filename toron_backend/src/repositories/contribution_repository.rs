use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::domain::{Contribution, ContributionId, Timestamp, UserId};

/// Persistence of contributions (activity entries).
#[async_trait]
pub trait ContributionRepository: Send + Sync {
    /// Returns the contribution `id`, deleted or not, or `None` when it was never stored.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn find(&self, id: ContributionId) -> Result<Option<Contribution>, RepositoryError>;

    /// Inserts `contribution`, or replaces the stored one with the same id when it is active and
    /// has the same owner and task. [`WriteOutcome::Skipped`] means another row kept that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn upsert(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError>;

    /// Overwrites the content and `updated_at` of the active contribution `contribution.id`
    /// owned by `contribution.owner_id`. [`WriteOutcome::Skipped`] means that owner has no
    /// active contribution with that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn update(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError>;

    /// Soft deletes the active contribution `id` of `owner` at `at`.
    /// [`WriteOutcome::Skipped`] means that owner has no active contribution with that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn soft_delete(
        &self,
        id: ContributionId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError>;
}
