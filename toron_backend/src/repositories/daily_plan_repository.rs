use async_trait::async_trait;

use super::{RepositoryError, WriteOutcome};
use crate::domain::{DailyPlan, DailyPlanId};

/// Persistence of daily plans.
#[async_trait]
pub trait DailyPlanRepository: Send + Sync {
    /// Returns the plan `id`, or `None` when it was never stored.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn find(&self, id: DailyPlanId) -> Result<Option<DailyPlan>, RepositoryError>;

    /// Inserts `plan`, or replaces the stored plan with the same id and owner.
    /// [`WriteOutcome::Skipped`] means the plan of another owner kept that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails.
    async fn upsert(&self, plan: &DailyPlan) -> Result<WriteOutcome, RepositoryError>;
}
