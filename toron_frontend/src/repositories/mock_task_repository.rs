use crate::models::Task;

use super::{TaskRepository, TaskRepositoryError};

/// An in-memory repository used until browser storage and PowerSync exist.
#[derive(Clone, Debug, Default)]
pub struct MockTaskRepository {
    tasks: Vec<Task>,
}

impl MockTaskRepository {
    #[allow(dead_code, reason = "used by tests and future story wiring")]
    pub fn new() -> Self {
        Self::default()
    }
}

impl TaskRepository for MockTaskRepository {
    fn list(&self) -> Result<Vec<Task>, TaskRepositoryError> {
        Ok(self.tasks.clone())
    }

    fn insert(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        self.tasks.push(task.clone());
        Ok(task)
    }

    fn update(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        let stored = self
            .tasks
            .iter_mut()
            .find(|stored| stored.id == task.id)
            .ok_or_else(|| TaskRepositoryError::NotFound(task.id.clone()))?;
        *stored = task.clone();
        Ok(task)
    }
}
