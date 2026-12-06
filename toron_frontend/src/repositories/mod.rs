//! Persistence ports and repository implementations.
#![allow(
    unused_imports,
    reason = "the browser storage repositories serve the import of old local data (story 4.6)"
)]
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "the PowerSync repositories are wired in the browser build only"
    )
)]

#[cfg(test)]
mod contract_tests;
mod contribution_repository;
mod json_records;
mod loaded_rows;
#[cfg(test)]
mod mock_contribution_repository;
#[cfg(test)]
mod mock_task_repository;
mod powersync_contribution_repository;
mod powersync_task_repository;
mod session_repository;
mod sql_contribution;
mod sql_task;
mod stored_contribution;
mod stored_contribution_repository;
mod stored_task;
mod stored_task_repository;
mod task_repository;

pub use contribution_repository::{ContributionRepository, ContributionRepositoryError};
#[allow(
    unused_imports,
    reason = "the browser build wires them to the PowerSync database"
)]
pub use loaded_rows::LoadedRows;
#[cfg(test)]
pub use mock_contribution_repository::MockContributionRepository;
#[cfg(test)]
pub use mock_task_repository::MockTaskRepository;
#[allow(
    unused_imports,
    reason = "the browser build wires them to the PowerSync database"
)]
pub use powersync_contribution_repository::{
    contributions_from_json, contributions_query, load_contributions,
    PowerSyncContributionRepository,
};
#[allow(
    unused_imports,
    reason = "the browser build wires them to the PowerSync database"
)]
pub use powersync_task_repository::{
    load_tasks, tasks_from_json, tasks_query, PowerSyncTaskRepository,
};
pub use session_repository::StoredSessionRepository;
pub use stored_contribution_repository::StoredContributionRepository;
pub use stored_task_repository::StoredTaskRepository;
pub use task_repository::{TaskRepository, TaskRepositoryError};
