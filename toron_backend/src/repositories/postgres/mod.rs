//! SQLx implementations of the repositories, on PostgreSQL.

mod accounts;
mod contributions;
mod daily_plans;
mod refresh_tokens;
mod reminders;
mod rows;
mod tasks;
mod users;

use async_trait::async_trait;
use sqlx::{PgPool, migrate::MigrateError, postgres::PgPoolOptions};
use std::time::Duration;

pub use accounts::PgAccountRepository;
pub use contributions::PgContributionRepository;
pub use daily_plans::PgDailyPlanRepository;
pub use refresh_tokens::PgRefreshTokenRepository;
pub use reminders::PgReminderRepository;
pub use tasks::PgTaskRepository;
pub use users::PgUserRepository;

use super::{DatabaseProbe, RepositoryError};
use crate::config::DatabaseUrl;

const MAX_CONNECTIONS: u32 = 10;
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens a connection pool to `url`.
///
/// Returns a [`RepositoryError`] when PostgreSQL cannot be reached.
pub async fn connect(url: &DatabaseUrl) -> Result<PgPool, RepositoryError> {
    Ok(PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect(url.expose())
        .await?)
}

/// Applies the migrations embedded from `migrations/` that have not run yet.
///
/// Returns a [`MigrateError`] when a migration fails or an applied one was modified.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// [`DatabaseProbe`] that runs `SELECT 1` on the pool.
#[derive(Clone, Debug)]
pub struct PgDatabaseProbe {
    pool: PgPool,
}

impl PgDatabaseProbe {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DatabaseProbe for PgDatabaseProbe {
    async fn ping(&self) -> Result<(), RepositoryError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}
