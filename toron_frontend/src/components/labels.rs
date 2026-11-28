use crate::models::SyncStatus;

/// Returns the French UI label describing a task's synchronization status.
pub fn sync_status_label(status: &SyncStatus) -> &'static str {
    match status {
        SyncStatus::Pending => "en attente de synchronisation",
        SyncStatus::Synced => "synchronisée",
        SyncStatus::Failed => "échec de synchronisation",
    }
}

/// Returns the French UI label describing whether a task is completed.
pub fn completion_label(completed: bool) -> &'static str {
    if completed {
        "Terminée"
    } else {
        "À faire"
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
    fn labels_completion_state() {
        assert_eq!(completion_label(true), "Terminée");
        assert_eq!(completion_label(false), "À faire");
    }
}
