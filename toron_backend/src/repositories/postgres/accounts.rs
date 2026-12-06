use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::tasks::outcome;
use crate::{
    auth::PasswordDigest,
    domain::{EmailAddress, UserId},
    repositories::{AccountRepository, NewAccount, RepositoryError, StoredAccount, WriteOutcome},
};

/// [`AccountRepository`] backed by the `users` and `credentials` tables.
#[derive(Clone, Debug)]
pub struct PgAccountRepository {
    pool: PgPool,
}

impl PgAccountRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AccountRepository for PgAccountRepository {
    async fn create(&self, account: &NewAccount) -> Result<WriteOutcome, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query("INSERT INTO users (id, created_at, updated_at) VALUES ($1, $2, $2)")
            .bind(account.user_id.as_uuid())
            .bind(account.created_at.as_datetime())
            .execute(&mut *transaction)
            .await?;
        let result = sqlx::query(
            "INSERT INTO credentials (user_id, email, password_hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $4)
             ON CONFLICT (email) DO NOTHING",
        )
        .bind(account.user_id.as_uuid())
        .bind(account.email.as_str())
        .bind(account.password.as_str())
        .bind(account.created_at.as_datetime())
        .execute(&mut *transaction)
        .await?;
        let written = outcome(&result);
        if written == WriteOutcome::Applied {
            transaction.commit().await?;
        } else {
            transaction.rollback().await?;
        }
        Ok(written)
    }

    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<StoredAccount>, RepositoryError> {
        let row: Option<(Uuid, String)> =
            sqlx::query_as("SELECT user_id, password_hash FROM credentials WHERE email = $1")
                .bind(email.as_str())
                .fetch_optional(&self.pool)
                .await?;
        row.map(|(user_id, password_hash)| {
            let corrupt = |reason: String| RepositoryError::CorruptRow {
                table: "credentials",
                id: user_id.to_string(),
                reason,
            };
            Ok(StoredAccount {
                user_id: UserId::from_uuid(user_id).map_err(|error| corrupt(error.to_string()))?,
                password: PasswordDigest::parse(&password_hash)
                    .map_err(|error| corrupt(error.to_string()))?,
            })
        })
        .transpose()
    }
}
