//! Persistence traits and their implementations.

mod account_repository;
mod contribution_repository;
mod daily_plan_repository;
mod database_probe;
mod error;
pub mod memory;
pub mod postgres;
mod refresh_token_repository;
mod reminder_repository;
mod task_repository;
mod user_repository;
mod write_outcome;

pub use account_repository::{AccountRepository, NewAccount, StoredAccount};
pub use contribution_repository::ContributionRepository;
pub use daily_plan_repository::DailyPlanRepository;
pub use database_probe::DatabaseProbe;
pub use error::RepositoryError;
pub use refresh_token_repository::{NewRefreshToken, RefreshTokenRepository, StoredRefreshToken};
pub use reminder_repository::ReminderRepository;
pub use task_repository::TaskRepository;
pub use user_repository::UserRepository;
pub use write_outcome::WriteOutcome;
