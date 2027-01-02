use async_trait::async_trait;

use super::RepositoryError;
use crate::domain::{DailyPlan, DailyPlanChanges, DailyPlanId, Timestamp, UserId};

/// Persistence of daily plans. Each write reads the stored plan and replaces it in one step, so
/// that simultaneous uploads of two devices never erase each other.
#[async_trait]
pub trait DailyPlanRepository: Send + Sync {
    /// Stores `plan`, merged with the one already stored ([`DailyPlan::merged_with`]), and returns
    /// the result, or `None` when the plan of another owner has that id.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn merge(&self, plan: DailyPlan) -> Result<Option<DailyPlan>, RepositoryError>;

    /// Applies `changes`, decided at `updated_at`, to the plan `id` of `owner`
    /// ([`DailyPlan::with_changes`]), and returns the result, or `None` when `owner` has no such
    /// plan.
    ///
    /// Returns a [`RepositoryError`] when the store fails or the stored row is invalid.
    async fn change(
        &self,
        owner: UserId,
        id: DailyPlanId,
        changes: &DailyPlanChanges,
        updated_at: Timestamp,
    ) -> Result<Option<DailyPlan>, RepositoryError>;
}
