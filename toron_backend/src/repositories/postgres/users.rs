use async_trait::async_trait;
use sqlx::PgPool;

use crate::{
    domain::{Timestamp, UserId},
    repositories::{RepositoryError, UserRepository},
};

/// [`UserRepository`] backed by the `users` table.
#[derive(Clone, Debug)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn ensure_exists(&self, id: UserId, now: Timestamp) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO users (id, created_at, updated_at) VALUES ($1, $2, $2)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(id.as_uuid())
        .bind(now.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
