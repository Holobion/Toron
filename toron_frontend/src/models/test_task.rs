use super::{
    SyncStatus, Task, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle,
    Timestamp,
};

/// Returns a `Backlog` task for tests, with `id` as its id and title and default values.
pub fn test_task(id: &str) -> Task {
    Task {
        id: TaskId::parse(id).expect("id"),
        title: TaskTitle::parse(id).expect("title"),
        description: TaskDescription::default(),
        status: TaskStatus::Backlog,
        schedule: TaskSchedule::default(),
        priority: TaskPriority::default(),
        abandoned_at: None,
        carried_from: None,
        triaged_at: None,
        to_deepen_since: None,
        created_at: Timestamp::from_millis(1),
        updated_at: Timestamp::from_millis(1),
        deleted_at: None,
        sync_status: SyncStatus::Synced,
    }
}
