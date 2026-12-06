use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::RefreshTokenDigest,
    domain::{Timestamp, UserId},
    repositories::{NewRefreshToken, RefreshTokenRepository, RepositoryError, StoredRefreshToken},
};

type RefreshTokenRow = (
    Uuid,
    Uuid,
    Uuid,
    DateTime<Utc>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
);

/// [`RefreshTokenRepository`] backed by the `refresh_tokens` table.
#[derive(Clone, Debug)]
pub struct PgRefreshTokenRepository {
    pool: PgPool,
}

impl PgRefreshTokenRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RefreshTokenRepository for PgRefreshTokenRepository {
    async fn insert(&self, token: &NewRefreshToken) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO refresh_tokens (id, family_id, user_id, token_hash, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(token.id)
        .bind(token.family_id)
        .bind(token.user_id.as_uuid())
        .bind(token.digest.as_bytes())
        .bind(token.created_at.as_datetime())
        .bind(token.expires_at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find(
        &self,
        digest: &RefreshTokenDigest,
    ) -> Result<Option<StoredRefreshToken>, RepositoryError> {
        let row: Option<RefreshTokenRow> = sqlx::query_as(
            "SELECT id, family_id, user_id, expires_at, rotated_at, revoked_at
             FROM refresh_tokens WHERE token_hash = $1",
        )
        .bind(digest.as_bytes())
        .fetch_optional(&self.pool)
        .await?;
        row.map(
            |(id, family_id, user_id, expires_at, rotated_at, revoked_at)| {
                let user_id =
                    UserId::from_uuid(user_id).map_err(|error| RepositoryError::CorruptRow {
                        table: "refresh_tokens",
                        id: id.to_string(),
                        reason: error.to_string(),
                    })?;
                Ok(StoredRefreshToken {
                    id,
                    family_id,
                    user_id,
                    expires_at: Timestamp::from_datetime(expires_at),
                    rotated_at: rotated_at.map(Timestamp::from_datetime),
                    revoked_at: revoked_at.map(Timestamp::from_datetime),
                })
            },
        )
        .transpose()
    }

    async fn mark_rotated(&self, id: Uuid, at: Timestamp) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            "UPDATE refresh_tokens SET rotated_at = $2
             WHERE id = $1 AND rotated_at IS NULL AND revoked_at IS NULL",
        )
        .bind(id)
        .bind(at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() == 1)
    }

    async fn purge_expired(&self, now: Timestamp) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM refresh_tokens WHERE expires_at < $1")
            .bind(now.as_datetime())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn revoke_family(&self, family_id: Uuid, at: Timestamp) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = $2
             WHERE family_id = $1 AND revoked_at IS NULL",
        )
        .bind(family_id)
        .bind(at.as_datetime())
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
