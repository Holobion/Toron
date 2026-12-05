use crate::{
    models::{SyncStatus, TaskDescriptionError, TaskStatus, TaskTitleError},
    repositories::TaskRepositoryError,
};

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

/// Returns the French label of the action that moves a task out of `status`.
pub fn status_action_label(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Backlog => "Planifier",
        TaskStatus::Todo => "Commencer",
        TaskStatus::Doing => "Terminer",
        TaskStatus::Done => "Rouvrir",
    }
}

/// Returns the French message shown to the user when a task title is rejected.
pub fn task_title_error_label(error: &TaskTitleError) -> String {
    match error {
        TaskTitleError::Empty => "Le titre ne peut pas être vide.".to_owned(),
        TaskTitleError::TooLong { max } => {
            format!("Le titre ne peut pas dépasser {max} caractères.")
        }
    }
}

/// Returns the French message shown to the user when a task description is rejected.
pub fn task_description_error_label(error: &TaskDescriptionError) -> String {
    match error {
        TaskDescriptionError::TooLong { max } => {
            format!("La description ne peut pas dépasser {max} caractères.")
        }
    }
}

/// Returns the French message shown to the user for a repository failure.
pub fn repository_error_label(error: &TaskRepositoryError) -> &'static str {
    match error {
        TaskRepositoryError::NotFound(_) => "Cette tâche est introuvable.",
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

    #[test]
    fn labels_repository_errors() {
        let error = TaskRepositoryError::NotFound(crate::models::TaskId::parse("x").expect("id"));
        assert_eq!(
            repository_error_label(&error),
            "Cette tâche est introuvable."
        );
    }

    #[test]
    fn labels_title_errors() {
        assert_eq!(
            task_title_error_label(&TaskTitleError::Empty),
            "Le titre ne peut pas être vide."
        );
        assert_eq!(
            task_title_error_label(&TaskTitleError::TooLong { max: 200 }),
            "Le titre ne peut pas dépasser 200 caractères."
        );
    }

    #[test]
    fn labels_every_status_action() {
        assert_eq!(status_action_label(TaskStatus::Backlog), "Planifier");
        assert_eq!(status_action_label(TaskStatus::Todo), "Commencer");
        assert_eq!(status_action_label(TaskStatus::Doing), "Terminer");
        assert_eq!(status_action_label(TaskStatus::Done), "Rouvrir");
    }

    #[test]
    fn labels_description_errors() {
        assert_eq!(
            task_description_error_label(&TaskDescriptionError::TooLong { max: 5000 }),
            "La description ne peut pas dépasser 5000 caractères."
        );
    }
}
