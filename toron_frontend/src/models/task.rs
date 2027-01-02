use super::{
    TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle, Timestamp,
};

#[derive(Clone, Debug, PartialEq)]
pub enum SyncStatus {
    Pending,
    Synced,
    #[allow(dead_code)]
    Failed,
}

/// A task as stored and shown; `deleted_at` is set once the task is soft deleted.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub status: TaskStatus,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub sync_status: SyncStatus,
}

impl Task {
    /// Returns whether the task has been soft deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}

/// The validated input needed to create a task.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct NewTask {
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
}

#[allow(dead_code)]
impl NewTask {
    /// Builds a [`NewTask`] with an empty description no date and
    /// the default priority.
    pub fn titled(title: TaskTitle) -> Self {
        Self {
            title,
            description: TaskDescription::default(),
            schedule: TaskSchedule::default(),
            priority: TaskPriority::default(),
        }
    }
}
