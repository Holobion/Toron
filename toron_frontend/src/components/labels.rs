use crate::{
    models::{
        ContributionContentError, SyncStatus, TaskDescriptionError, TaskFilter, TaskStatus,
        TaskTitleError,
    },
    repositories::{ContributionRepositoryError, TaskRepositoryError},
    state::StoreError,
    storage::StorageError,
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

/// Returns the French label of a home list filter.
pub fn task_filter_label(filter: TaskFilter) -> &'static str {
    match filter {
        TaskFilter::Active => "À faire et en cours",
        TaskFilter::Backlog => "Backlog",
        TaskFilter::Done => "Terminées",
    }
}

/// Returns the friendly French message shown when the list for `filter` is empty.
pub fn empty_list_label(filter: TaskFilter) -> &'static str {
    match filter {
        TaskFilter::Active => "Rien à faire pour le moment. Ajoute une tâche avec le bouton +.",
        TaskFilter::Backlog => "Le backlog est vide.",
        TaskFilter::Done => "Aucune tâche terminée pour le moment.",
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

/// Returns the French message shown to the user when a contribution is rejected.
pub fn contribution_content_error_label(error: &ContributionContentError) -> String {
    match error {
        ContributionContentError::Empty => "L'entrée ne peut pas être vide.".to_owned(),
        ContributionContentError::TooLong { max } => {
            format!("L'entrée ne peut pas dépasser {max} caractères.")
        }
    }
}

/// Returns the French message shown to the user when local storage fails.
pub fn storage_error_label(error: &StorageError) -> &'static str {
    match error {
        StorageError::Unavailable => "Le stockage du navigateur est indisponible.",
        StorageError::Corrupted { .. } => "Les données enregistrées sont illisibles.",
        StorageError::WriteFailed { .. } => {
            "Impossible d'enregistrer les données (stockage plein ?)."
        }
    }
}

/// Returns the French message shown to the user for a failed store action.
pub fn store_error_label(error: &StoreError) -> &'static str {
    match error {
        StoreError::Task(TaskRepositoryError::NotFound(_)) => "Cette tâche est introuvable.",
        StoreError::Contribution(ContributionRepositoryError::NotFound(_)) => {
            "Cette entrée est introuvable."
        }
        StoreError::Task(TaskRepositoryError::Storage(error))
        | StoreError::Contribution(ContributionRepositoryError::Storage(error)) => {
            storage_error_label(error)
        }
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
            store_error_label(&StoreError::Task(error)),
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

    #[test]
    fn labels_contribution_errors() {
        assert_eq!(
            contribution_content_error_label(&ContributionContentError::Empty),
            "L'entrée ne peut pas être vide."
        );
        assert_eq!(
            contribution_content_error_label(&ContributionContentError::TooLong { max: 5000 }),
            "L'entrée ne peut pas dépasser 5000 caractères."
        );
    }

    #[test]
    fn labels_storage_errors() {
        assert_eq!(
            storage_error_label(&StorageError::Corrupted { key: "k".into() }),
            "Les données enregistrées sont illisibles."
        );
        assert_eq!(
            storage_error_label(&StorageError::Unavailable),
            "Le stockage du navigateur est indisponible."
        );
    }

    #[test]
    fn labels_filters_and_their_empty_lists() {
        for filter in TaskFilter::ALL {
            assert!(!task_filter_label(filter).is_empty());
            assert!(!empty_list_label(filter).is_empty());
        }
        assert_eq!(task_filter_label(TaskFilter::Done), "Terminées");
    }
}
