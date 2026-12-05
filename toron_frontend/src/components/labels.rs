use crate::models::{SyncStatus, TaskStatus};

/// Returns the French UI label describing a task's synchronization status.
pub fn sync_status_label(status: &SyncStatus) -> &'static str {
    match status {
        SyncStatus::Pending => "en attente de synchronisation",
        SyncStatus::Synced => "synchronisée",
        SyncStatus::Failed => "échec de synchronisation",
    }
}

/// Returns the French UI label describing a task's status.
pub fn task_status_label(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Backlog => "Backlog",
        TaskStatus::Todo => "À faire",
        TaskStatus::Doing => "En cours",
        TaskStatus::Done => "Terminée",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_every_sync_status() {
        assert_eq!(
            sync_status_label(&SyncStatus::Pending),
            "en attente de synchronisation"
        );
        assert_eq!(sync_status_label(&SyncStatus::Synced), "synchronisée");
        assert_eq!(
            sync_status_label(&SyncStatus::Failed),
            "échec de synchronisation"
        );
    }

    #[test]
    fn labels_every_task_status() {
        assert_eq!(task_status_label(TaskStatus::Backlog), "Backlog");
        assert_eq!(task_status_label(TaskStatus::Todo), "À faire");
        assert_eq!(task_status_label(TaskStatus::Doing), "En cours");
        assert_eq!(task_status_label(TaskStatus::Done), "Terminée");
    }
}
