use crate::{
    models::{Task, TaskId},
    storage::StorageError,
};

/// Reason a repository operation failed.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub enum TaskRepositoryError {
    NotFound(TaskId),
    Storage(StorageError),
}

impl From<StorageError> for TaskRepositoryError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

/// Persistence port for tasks. Implementations store tasks exactly as given, deleted ones included.
#[allow(dead_code)]
pub trait TaskRepository {
    /// Returns every stored task, soft-deleted ones included.
    fn list(&self) -> Result<Vec<Task>, TaskRepositoryError>;

    /// Stores a new task.
    fn insert(&mut self, task: Task) -> Result<Task, TaskRepositoryError>;

    /// Replaces the stored task that has the same id.
    ///
    /// Returns [`TaskRepositoryError::NotFound`] when no stored task has that id.
    fn update(&mut self, task: Task) -> Result<Task, TaskRepositoryError>;
}
