use async_trait::async_trait;
use sqlx::PgPool;

use super::{rows::DailyPlanRow, tasks::outcome};
use crate::{
    domain::{DailyPlan, DailyPlanId, TaskId, Timestamp},
    repositories::{DailyPlanRepository, RepositoryError, WriteOutcome},
};

/// [`DailyPlanRepository`] backed by the `daily_plans` table.
#[derive(Clone, Debug)]
pub struct PgDailyPlanRepository {
    pool: PgPool,
}

impl PgDailyPlanRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DailyPlanRepository for PgDailyPlanRepository {
    async fn find(&self, id: DailyPlanId) -> Result<Option<DailyPlan>, RepositoryError> {
        sqlx::query_as::<_, DailyPlanRow>(
            "SELECT id, owner_id, day, triaged_at, top_task_id, completed_at, created_at, updated_at
             FROM daily_plans WHERE id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await?
        .map(DailyPlan::try_from)
        .transpose()
    }

    async fn upsert(&self, plan: &DailyPlan) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO daily_plans (id, owner_id, day, triaged_at, top_task_id, completed_at,
                                      created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (id) DO UPDATE SET
                 triaged_at = EXCLUDED.triaged_at,
                 top_task_id = EXCLUDED.top_task_id,
                 completed_at = EXCLUDED.completed_at,
                 created_at = EXCLUDED.created_at,
                 updated_at = EXCLUDED.updated_at
             WHERE daily_plans.owner_id = EXCLUDED.owner_id",
        )
        .bind(plan.id.as_uuid())
        .bind(plan.owner_id.as_uuid())
        .bind(plan.day.as_date())
        .bind(plan.triaged_at.map(Timestamp::as_datetime))
        .bind(plan.top_task_id.map(TaskId::as_uuid))
        .bind(plan.completed_at.map(Timestamp::as_datetime))
        .bind(plan.created_at.as_datetime())
        .bind(plan.updated_at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }
}
