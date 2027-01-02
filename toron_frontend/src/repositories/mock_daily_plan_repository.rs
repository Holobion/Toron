use super::DailyPlanRepository;
use crate::{models::DailyPlan, storage::StorageError};

/// An in-memory daily plan repository for tests.
#[derive(Clone, Debug, Default)]
pub struct MockDailyPlanRepository {
    plans: Vec<DailyPlan>,
}

impl DailyPlanRepository for MockDailyPlanRepository {
    fn list(&self) -> Result<Vec<DailyPlan>, StorageError> {
        Ok(self.plans.clone())
    }

    fn save(&mut self, plan: DailyPlan) -> Result<DailyPlan, StorageError> {
        self.plans.retain(|stored| stored.id != plan.id);
        self.plans.push(plan.clone());
        Ok(plan)
    }
}
