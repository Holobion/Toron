use crate::models::{SyncStatus, Task, TaskDescription, TaskId, TaskStatus, TaskTitle, Timestamp};

/// Returns the sample tasks shown on the very first launch.
pub fn seed_tasks() -> Vec<Task> {
    let seeded_at = Timestamp::from_millis(1);
    vec![Task {
        id: TaskId::parse("mock-1").expect("seed id is valid"),
        title: TaskTitle::parse("Préparer la première tâche").expect("seed title is valid"),
        description: TaskDescription::default(),
        status: TaskStatus::Todo,
        created_at: seeded_at,
        updated_at: seeded_at,
        deleted_at: None,
        sync_status: SyncStatus::Synced,
    }]
}
