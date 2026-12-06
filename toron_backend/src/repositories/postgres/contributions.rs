use async_trait::async_trait;
use sqlx::PgPool;

use super::{rows::ContributionRow, tasks::outcome};
use crate::{
    domain::{Contribution, ContributionId, Timestamp, UserId},
    repositories::{ContributionRepository, RepositoryError, WriteOutcome},
};

/// [`ContributionRepository`] backed by the `contributions` table.
#[derive(Clone, Debug)]
pub struct PgContributionRepository {
    pool: PgPool,
}

impl PgContributionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ContributionRepository for PgContributionRepository {
    async fn find(&self, id: ContributionId) -> Result<Option<Contribution>, RepositoryError> {
        sqlx::query_as::<_, ContributionRow>(
            "SELECT id, task_id, owner_id, content, created_at, updated_at, deleted_at
             FROM contributions WHERE id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await?
        .map(Contribution::try_from)
        .transpose()
    }

    async fn upsert(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "INSERT INTO contributions (id, task_id, owner_id, content, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (id) DO UPDATE SET
                 content = EXCLUDED.content,
                 updated_at = EXCLUDED.updated_at
             WHERE contributions.owner_id = EXCLUDED.owner_id
               AND contributions.task_id = EXCLUDED.task_id
               AND contributions.deleted_at IS NULL",
        )
        .bind(contribution.id.as_uuid())
        .bind(contribution.task_id.as_uuid())
        .bind(contribution.owner_id.as_uuid())
        .bind(contribution.content.as_str())
        .bind(contribution.created_at.as_datetime())
        .bind(contribution.updated_at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }

    async fn update(&self, contribution: &Contribution) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "UPDATE contributions SET content = $2, updated_at = $3
             WHERE id = $1 AND owner_id = $4 AND deleted_at IS NULL",
        )
        .bind(contribution.id.as_uuid())
        .bind(contribution.content.as_str())
        .bind(contribution.updated_at.as_datetime())
        .bind(contribution.owner_id.as_uuid())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }

    async fn soft_delete(
        &self,
        id: ContributionId,
        owner: UserId,
        at: Timestamp,
    ) -> Result<WriteOutcome, RepositoryError> {
        let result = sqlx::query(
            "UPDATE contributions SET deleted_at = $2, updated_at = GREATEST(updated_at, $2)
             WHERE id = $1 AND owner_id = $3 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(at.as_datetime())
        .bind(owner.as_uuid())
        .execute(&self.pool)
        .await?;
        Ok(outcome(&result))
    }
}
