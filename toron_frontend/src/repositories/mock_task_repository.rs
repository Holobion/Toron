use crate::models::{SyncStatus, Task, TaskDescription, TaskId, TaskStatus, TaskTitle, Timestamp};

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

    /// Builds a repository holding one synchronized sample task.
    pub fn with_seed_data() -> Self {
        let seeded_at = Timestamp::from_millis(1);
        Self {
            tasks: vec![Task {
                id: TaskId::parse("mock-1").expect("seed id is valid"),
                title: TaskTitle::parse("Préparer la première tâche").expect("seed title is valid"),
                description: TaskDescription::default(),
                status: TaskStatus::Todo,
                created_at: seeded_at,
                updated_at: seeded_at,
                deleted_at: None,
                sync_status: SyncStatus::Synced,
            }],
        }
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
