use crate::{
    repositories::{ContributionRepositoryError, TaskRepositoryError},
    sync::DatabaseError,
};

/// Why the latest store action failed.
#[derive(Clone, Debug, PartialEq)]
pub enum StoreError {
    Task(TaskRepositoryError),
    Contribution(ContributionRepositoryError),
    Database(DatabaseError),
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

impl From<DatabaseError> for StoreError {
    fn from(error: DatabaseError) -> Self {
        Self::Database(error)
    }
}
