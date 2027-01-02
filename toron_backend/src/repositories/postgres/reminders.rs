use async_trait::async_trait;
use sqlx::PgPool;

use super::tasks::outcome;
use crate::{
    domain::{Reminder, TaskId, Timestamp, UserId},
    repositories::{ReminderRepository, RepositoryError, WriteOutcome},
};

/// [`ReminderRepository`] backed by the `reminders` table.
#[derive(Clone, Debug)]
pub struct PgReminderRepository {
    pool: PgPool,
}

impl PgReminderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ReminderRepository for PgReminderRepository {
    async fn record(&self, reminder: &Reminder) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO reminders (id, owner_id, task_id, due_at, shown_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (id) DO UPDATE SET
                 shown_at = LEAST(reminders.shown_at, EXCLUDED.shown_at)
             WHERE reminders.owner_id = EXCLUDED.owner_id",
        )
        .bind(reminder.id.as_uuid())
        .bind(reminder.owner_id.as_uuid())
        .bind(reminder.task_id.map(TaskId::as_uuid))
        .bind(reminder.due_at.to_string())
        .bind(reminder.shown_at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }

    async fn forget_before(&self, owner: UserId, limit: Timestamp) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM reminders WHERE owner_id = $1 AND shown_at < $2")
            .bind(owner.as_uuid())
            .bind(limit.as_datetime())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
