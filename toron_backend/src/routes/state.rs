use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    auth::TokenKey,
    repositories::{
        DatabaseProbe,
        memory::MemoryStore,
        postgres::{PgContributionRepository, PgDatabaseProbe, PgTaskRepository, PgUserRepository},
    },
    services::{Clock, ContributionService, TaskService},
};

/// Services shared by every handler.
#[derive(Clone)]
pub struct AppState {
    pub tasks: TaskService,
    pub contributions: ContributionService,
    pub database: Arc<dyn DatabaseProbe>,
    pub token_key: Arc<TokenKey>,
}

impl AppState {
    /// Builds the state on PostgreSQL repositories sharing `pool`, signing tokens with
    /// `token_key`.
    pub fn postgres(pool: PgPool, clock: Arc<dyn Clock>, token_key: Arc<TokenKey>) -> Self {
        let users = Arc::new(PgUserRepository::new(pool.clone()));
        let tasks = Arc::new(PgTaskRepository::new(pool.clone()));
        let contributions = Arc::new(PgContributionRepository::new(pool.clone()));
        Self {
            tasks: TaskService::new(tasks.clone(), users.clone(), clock.clone()),
            contributions: ContributionService::new(contributions, tasks, users, clock),
            database: Arc::new(PgDatabaseProbe::new(pool)),
            token_key,
        }
    }

    /// Builds the state on an in-memory store, signing tokens with `token_key`, for tests.
    pub fn memory(
        store: Arc<MemoryStore>,
        clock: Arc<dyn Clock>,
        token_key: Arc<TokenKey>,
    ) -> Self {
        Self {
            tasks: TaskService::new(store.clone(), store.clone(), clock.clone()),
            contributions: ContributionService::new(
                store.clone(),
                store.clone(),
                store.clone(),
                clock,
            ),
            database: store,
            token_key,
        }
    }
}
