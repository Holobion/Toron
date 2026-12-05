//! Persistence ports and repository implementations.

mod contribution_repository;
mod json_records;
#[cfg(test)]
mod mock_contribution_repository;
#[cfg(test)]
mod mock_task_repository;
mod seed_data;
mod stored_contribution;
mod stored_contribution_repository;
mod stored_task;
mod stored_task_repository;
mod task_repository;

pub use contribution_repository::{ContributionRepository, ContributionRepositoryError};
#[cfg(test)]
pub use mock_contribution_repository::MockContributionRepository;
#[cfg(test)]
pub use mock_task_repository::MockTaskRepository;
pub use seed_data::seed_tasks;
pub use stored_contribution_repository::StoredContributionRepository;
pub use stored_task_repository::StoredTaskRepository;
pub use task_repository::{TaskRepository, TaskRepositoryError};
