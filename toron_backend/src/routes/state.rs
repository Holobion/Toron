use std::{sync::Arc, time::Duration};

use sqlx::PgPool;

use super::auth::{ClientAddress, RefreshCookie};
use crate::{
    auth::{HashError, PasswordHasher, RateLimiter, TokenIssuer, TokenKey},
    config::AuthSettings,
    repositories::{
        AccountRepository, DatabaseProbe, RefreshTokenRepository,
        memory::MemoryStore,
        postgres::{
            PgAccountRepository, PgContributionRepository, PgDailyPlanRepository, PgDatabaseProbe,
            PgRefreshTokenRepository, PgReminderRepository, PgTaskRepository,
        },
    },
    services::{
        AuthService, Clock, ContributionService, DailyPlanService, ReminderService, TaskService,
    },
};

/// Window of the per-client-address rate limit on the auth endpoints.
const AUTH_RATE_WINDOW: Duration = Duration::from_secs(60);

/// What authentication needs: the signing key, the settings and the password hasher.
#[derive(Clone)]
pub struct AuthSetup {
    pub token_key: Arc<TokenKey>,
    pub settings: AuthSettings,
    pub hasher: Arc<PasswordHasher>,
}

impl AuthSetup {
    /// Setup for tests: default settings and the cheapest password hashing.
    ///
    /// Returns a [`HashError`] when the hasher cannot be built.
    pub fn for_tests(token_key: Arc<TokenKey>) -> Result<Self, HashError> {
        Ok(Self {
            token_key,
            settings: AuthSettings::default(),
            hasher: Arc::new(PasswordHasher::fast_for_tests()?),
        })
    }
}

/// The services applying uploaded client changes, one per synchronized table.
struct WriteServices {
    tasks: TaskService,
    contributions: ContributionService,
    daily_plans: DailyPlanService,
    reminders: ReminderService,
}

/// Services shared by every handler.
#[derive(Clone)]
pub struct AppState {
    pub tasks: TaskService,
    pub contributions: ContributionService,
    pub daily_plans: DailyPlanService,
    pub reminders: ReminderService,
    pub auth: AuthService,
    pub database: Arc<dyn DatabaseProbe>,
    pub token_key: Arc<TokenKey>,
    pub auth_rate_limiter: Arc<RateLimiter<ClientAddress>>,
    pub trust_proxy_headers: bool,
    pub refresh_cookie: RefreshCookie,
}

impl AppState {
    /// Builds the state on PostgreSQL repositories sharing `pool`.
    pub fn postgres(pool: PgPool, clock: Arc<dyn Clock>, auth: AuthSetup) -> Self {
        let tasks = Arc::new(PgTaskRepository::new(pool.clone()));
        let contributions = Arc::new(PgContributionRepository::new(pool.clone()));
        let accounts = Arc::new(PgAccountRepository::new(pool.clone()));
        let daily_plans = Arc::new(PgDailyPlanRepository::new(pool.clone()));
        let reminders = Arc::new(PgReminderRepository::new(pool.clone()));
        Self::assemble(
            WriteServices {
                tasks: TaskService::new(tasks.clone(), clock.clone()),
                contributions: ContributionService::new(
                    contributions,
                    tasks.clone(),
                    clock.clone(),
                ),
                daily_plans: DailyPlanService::new(daily_plans, tasks.clone(), clock.clone()),
                reminders: ReminderService::new(reminders, tasks, clock.clone()),
            },
            accounts,
            Arc::new(PgRefreshTokenRepository::new(pool.clone())),
            Arc::new(PgDatabaseProbe::new(pool)),
            clock,
            auth,
        )
    }

    /// Builds the state on an in-memory store, for tests.
    pub fn memory(store: Arc<MemoryStore>, clock: Arc<dyn Clock>, auth: AuthSetup) -> Self {
        Self::assemble(
            WriteServices {
                tasks: TaskService::new(store.clone(), clock.clone()),
                contributions: ContributionService::new(
                    store.clone(),
                    store.clone(),
                    clock.clone(),
                ),
                daily_plans: DailyPlanService::new(store.clone(), store.clone(), clock.clone()),
                reminders: ReminderService::new(store.clone(), store.clone(), clock.clone()),
            },
            store.clone(),
            store.clone(),
            store,
            clock,
            auth,
        )
    }

    fn assemble(
        writes: WriteServices,
        accounts: Arc<dyn AccountRepository>,
        refresh_tokens: Arc<dyn RefreshTokenRepository>,
        database: Arc<dyn DatabaseProbe>,
        clock: Arc<dyn Clock>,
        auth: AuthSetup,
    ) -> Self {
        let issuer = TokenIssuer::new(
            auth.token_key.clone(),
            auth.settings.audience.clone(),
            auth.settings.access_token_ttl,
        );
        Self {
            tasks: writes.tasks,
            contributions: writes.contributions,
            daily_plans: writes.daily_plans,
            reminders: writes.reminders,
            auth: AuthService::new(accounts, refresh_tokens, auth.hasher, issuer, clock),
            database,
            token_key: auth.token_key,
            auth_rate_limiter: Arc::new(RateLimiter::new(
                auth.settings.rate_limit.per_minute(),
                AUTH_RATE_WINDOW,
            )),
            trust_proxy_headers: auth.settings.trust_proxy_headers,
            refresh_cookie: RefreshCookie::new(auth.settings.secure_cookies),
        }
    }
}
