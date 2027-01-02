use async_trait::async_trait;
use sqlx::{PgPool, postgres::PgQueryResult};

use super::rows::TaskRow;
use crate::{
    domain::{LocalDate, Task, TaskId, Timestamp, UserId},
    repositories::{RepositoryError, TaskRepository, WriteOutcome},
};

/// [`TaskRepository`] backed by the `tasks` table.
#[derive(Clone, Debug)]
pub struct PgTaskRepository {
    pool: PgPool,
}

impl PgTaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Maps the number of affected rows of a single-row write to a [`WriteOutcome`].
pub(super) fn outcome(result: &PgQueryResult) -> WriteOutcome {
    if result.rows_affected() == 1 {
        WriteOutcome::Applied
    } else {
        WriteOutcome::Skipped
    }
}

#[async_trait]
impl TaskRepository for PgTaskRepository {
    async fn find(&self, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        sqlx::query_as::<_, TaskRow>(
            "SELECT id, owner_id, title, description, status::text AS status,
                    schedule, priority::text AS priority, abandoned_at, carried_from,
                    triaged_at, to_deepen_since, created_at, updated_at, deleted_at
             FROM tasks WHERE id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await?
        .map(Task::try_from)
        .transpose()
    }

    async fn upsert(&self, task: &Task) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO tasks (id, owner_id, title, description, status, schedule, priority,
                                abandoned_at, carried_from, triaged_at, to_deepen_since,
                                created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5::task_status, $6, $7::task_priority, $8, $9, $10, $11,
                     $12, $13)
             ON CONFLICT (id) DO UPDATE SET
                 title = EXCLUDED.title,
                 description = EXCLUDED.description,
                 status = EXCLUDED.status,
                 schedule = EXCLUDED.schedule,
                 priority = EXCLUDED.priority,
                 abandoned_at = EXCLUDED.abandoned_at,
                 carried_from = EXCLUDED.carried_from,
                 triaged_at = EXCLUDED.triaged_at,
                 to_deepen_since = EXCLUDED.to_deepen_since,
                 updated_at = EXCLUDED.updated_at
             WHERE tasks.owner_id = EXCLUDED.owner_id AND tasks.deleted_at IS NULL",
        )
        .bind(task.id.as_uuid())
        .bind(task.owner_id.as_uuid())
        .bind(task.title.as_str())
        .bind(task.description.as_str())
        .bind(task.status.as_str())
        .bind(task.schedule.to_string())
        .bind(task.priority.as_str())
        .bind(task.abandoned_at.map(Timestamp::as_datetime))
        .bind(task.carried_from.map(LocalDate::as_date))
        .bind(task.triaged_at.map(Timestamp::as_datetime))
        .bind(task.to_deepen_since.map(Timestamp::as_datetime))
        .bind(task.created_at.as_datetime())
        .bind(task.updated_at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }

    async fn update(&self, task: &Task) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "UPDATE tasks
             SET title = $2, description = $3, status = $4::task_status, schedule = $5,
                 priority = $6::task_priority, abandoned_at = $7, carried_from = $8,
                 triaged_at = $9, to_deepen_since = $10, updated_at = $11
             WHERE id = $1 AND owner_id = $12 AND deleted_at IS NULL",
        )
        .bind(task.id.as_uuid())
        .bind(task.title.as_str())
        .bind(task.description.as_str())
        .bind(task.status.as_str())
        .bind(task.schedule.to_string())
        .bind(task.priority.as_str())
        .bind(task.abandoned_at.map(Timestamp::as_datetime))
        .bind(task.carried_from.map(LocalDate::as_date))
        .bind(task.triaged_at.map(Timestamp::as_datetime))
        .bind(task.to_deepen_since.map(Timestamp::as_datetime))
        .bind(task.updated_at.as_datetime())
        .bind(task.owner_id.as_uuid())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }

    async fn soft_delete(
        &self,
        id: TaskId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        let result = sqlx::query(
            "UPDATE tasks SET deleted_at = $2, updated_at = GREATEST(updated_at, $2)
             WHERE id = $1 AND owner_id = $3 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(at.as_datetime())
        .bind(owner.as_uuid())
        .execute(&mut *transaction)
        .await?;
        if outcome(&result) == WriteOutcome::Applied {
            sqlx::query(
                "UPDATE contributions SET deleted_at = $2, updated_at = GREATEST(updated_at, $2)
                 WHERE task_id = $1 AND deleted_at IS NULL",
            )
            .bind(id.as_uuid())
            .bind(at.as_datetime())
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(outcome(&result))
    }
}
