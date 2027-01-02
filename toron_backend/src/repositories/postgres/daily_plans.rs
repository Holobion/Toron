use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};

use super::rows::DailyPlanRow;
use crate::{
    domain::{DailyPlan, DailyPlanChanges, DailyPlanId, TaskId, Timestamp, UserId},
    repositories::{DailyPlanRepository, RepositoryError},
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

/// Returns the plan `id`, locked until the transaction of `connection` ends.
async fn lock(
    connection: &mut PgConnection,
    id: DailyPlanId,
) -> Result<Option<DailyPlan>, RepositoryError> {
    sqlx::query_as::<_, DailyPlanRow>(
        "SELECT id, owner_id, day, triaged_at, top_task_id, completed_at, created_at, updated_at
         FROM daily_plans WHERE id = $1 FOR UPDATE",
    )
    .bind(id.as_uuid())
    .fetch_optional(connection)
    .await?
    .map(DailyPlan::try_from)
    .transpose()
}

/// Inserts `plan` and returns whether it was new. Waits for another transaction inserting it.
async fn insert(connection: &mut PgConnection, plan: &DailyPlan) -> Result<bool, RepositoryError> {
    let result = sqlx::query(
        "INSERT INTO daily_plans (id, owner_id, day, triaged_at, top_task_id, completed_at,
                                  created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(plan.id.as_uuid())
    .bind(plan.owner_id.as_uuid())
    .bind(plan.day.as_date())
    .bind(plan.triaged_at.map(Timestamp::as_datetime))
    .bind(plan.top_task_id.map(TaskId::as_uuid))
    .bind(plan.completed_at.map(Timestamp::as_datetime))
    .bind(plan.created_at.as_datetime())
    .bind(plan.updated_at.as_datetime())
    .execute(connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

async fn replace(connection: &mut PgConnection, plan: &DailyPlan) -> Result<(), RepositoryError> {
    sqlx::query(
        "UPDATE daily_plans
         SET triaged_at = $2, top_task_id = $3, completed_at = $4, created_at = $5,
             updated_at = $6
         WHERE id = $1",
    )
    .bind(plan.id.as_uuid())
    .bind(plan.triaged_at.map(Timestamp::as_datetime))
    .bind(plan.top_task_id.map(TaskId::as_uuid))
    .bind(plan.completed_at.map(Timestamp::as_datetime))
    .bind(plan.created_at.as_datetime())
    .bind(plan.updated_at.as_datetime())
    .execute(connection)
    .await?;
    Ok(())
}

#[async_trait]
impl DailyPlanRepository for PgDailyPlanRepository {
    async fn merge(&self, plan: DailyPlan) -> Result<Option<DailyPlan>, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        if insert(&mut transaction, &plan).await? {
            transaction.commit().await?;
            return Ok(Some(plan));
        }
        let stored = lock(&mut transaction, plan.id).await?;
        let Some(stored) = stored.filter(|stored| stored.owner_id == plan.owner_id) else {
            return Ok(None);
        };
        let merged = plan.merged_with(&stored);
        replace(&mut transaction, &merged).await?;
        transaction.commit().await?;
        Ok(Some(merged))
    }

    async fn change(
        &self,
        owner: UserId,
        id: DailyPlanId,
        changes: &DailyPlanChanges,
        updated_at: Timestamp,
    ) -> Result<Option<DailyPlan>, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        let stored = lock(&mut transaction, id).await?;
        let Some(stored) = stored.filter(|stored| stored.owner_id == owner) else {
            return Ok(None);
        };
        let changed = stored.with_changes(changes, updated_at);
        replace(&mut transaction, &changed).await?;
        transaction.commit().await?;
        Ok(Some(changed))
    }
}
