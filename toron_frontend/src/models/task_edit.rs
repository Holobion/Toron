use super::{TaskDescription, TaskPriority, TaskSchedule, TaskTitle};

/// The validated values of the task edit form, replacing those of the task in one change.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskEdit {
    pub title: TaskTitle,
    pub description: TaskDescription,
    pub schedule: TaskSchedule,
    pub priority: TaskPriority,
}
