use crate::{models::DailyPlan, storage::StorageError};

/// Persistence port for daily plans.
pub trait DailyPlanRepository {
    /// Returns every stored plan.
    fn list(&self) -> Result<Vec<DailyPlan>, StorageError>;

    /// Stores `plan`, replacing the stored plan that has the same id.
    fn save(&mut self, plan: DailyPlan) -> Result<DailyPlan, StorageError>;
}
