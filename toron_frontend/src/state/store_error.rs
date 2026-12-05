use crate::repositories::{ContributionRepositoryError, TaskRepositoryError};

/// Why the latest store action failed.
#[derive(Clone, Debug, PartialEq)]
pub enum StoreError {
    Task(TaskRepositoryError),
    Contribution(ContributionRepositoryError),
}

impl From<TaskRepositoryError> for StoreError {
    fn from(error: TaskRepositoryError) -> Self {
        Self::Task(error)
    }
}

impl From<ContributionRepositoryError> for StoreError {
    fn from(error: ContributionRepositoryError) -> Self {
        Self::Contribution(error)
    }
}
