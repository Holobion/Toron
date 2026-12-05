use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::domain::{Contribution, ContributionId, Timestamp};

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

    /// Overwrites the content and `updated_at` of the active contribution `contribution.id`.
    /// [`WriteOutcome::Skipped`] means no active contribution has that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn update(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError>;

    /// Soft deletes the active contribution `id` at `at`.
    /// [`WriteOutcome::Skipped`] means no active contribution has that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn soft_delete(
        &self,
        id: ContributionId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError>;
}
