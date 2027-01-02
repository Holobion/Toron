use crate::{
    components::AuthMode,
    models::{
        ContributionContentError, EmailError, HomeView, LocalDate, MissingField, PasswordError,
        RitualStep, SyncStatus, TaskDescriptionError, TaskFilter, TaskPriority, TaskStatus,
        TaskTitleError, TimeOfDay,
    },
    notifications::NotificationAccess,
    repositories::{ContributionRepositoryError, TaskRepositoryError},
    services::AuthError,
    state::{StoreError, Undo, UndoableAction},
    storage::StorageError,
    sync::{DatabaseError, SyncState, SyncSummary},
};

/// Returns the French UI label describing a task's synchronization status.
pub fn sync_status_label(status: &SyncStatus) -> &'static str {
    match status {
        SyncStatus::Pending => "en attente de synchronisation",
        SyncStatus::Synced => "synchronisée",
        SyncStatus::Failed => "échec de synchronisation",
    }
}

/// Returns the French UI label describing the synchronization as a whole: the connection, then
/// the changes still waiting to be uploaded or refused by the server.
pub fn sync_state_label(state: &SyncState) -> String {
    let connection = match state.summary() {
        SyncSummary::Offline => "Hors ligne",
        SyncSummary::Connecting => "Connexion…",
        SyncSummary::Syncing => "Synchronisation en cours",
        SyncSummary::UpToDate => "À jour",
    };
    let changes = |count: u32, singular: &str, plural: &str| match count {
        1 => format!("1 modification {singular}"),
        count => format!("{count} modifications {plural}"),
    };
    match (state.queue.failed, state.queue.pending) {
        (0, 0) => connection.to_owned(),
        (0, pending) => format!(
            "{connection} — {}",
            changes(pending, "en attente", "en attente")
        ),
        (failed, _) => format!("{connection} — {}", changes(failed, "refusée", "refusées")),
    }
}

/// Returns the identifier of the global indicator's state, for styling and tests.
pub fn sync_summary_name(summary: SyncSummary) -> &'static str {
    match summary {
        SyncSummary::Offline => "offline",
        SyncSummary::Connecting => "connecting",
        SyncSummary::Syncing => "syncing",
        SyncSummary::UpToDate => "up-to-date",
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

/// Returns the short name of a task's priority, from "P1" to "P5".
pub fn task_priority_label(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::P1 => "P1",
        TaskPriority::P2 => "P2",
        TaskPriority::P3 => "P3",
        TaskPriority::P4 => "P4",
        TaskPriority::P5 => "P5",
    }
}

/// Returns the French explanation of a priority, for a choice or a tooltip.
pub fn task_priority_description(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::P1 => "P1 – la plus haute",
        TaskPriority::P2 => "P2 – haute",
        TaskPriority::P3 => "P3 – normale",
        TaskPriority::P4 => "P4 – basse",
        TaskPriority::P5 => "P5 – la plus basse",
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

/// Returns the French label of a view of the home page.
pub fn home_view_label(view: HomeView) -> &'static str {
    match view {
        HomeView::Today => "Aujourd'hui",
        HomeView::List(TaskFilter::Active) => "À faire et en cours",
        HomeView::List(TaskFilter::Backlog) => "Backlog",
        HomeView::List(TaskFilter::Done) => "Terminées",
        HomeView::List(TaskFilter::Abandoned) => "Abandonnées",
    }
}

/// Returns the French label of the link to the `count` planned tasks without a date.
pub fn undated_tasks_label(count: usize) -> String {
    match count {
        1 => "1 tâche sans date".to_owned(),
        count => format!("{count} tâches sans date"),
    }
}

/// Returns the friendly French message shown when the list for `filter` is empty.
pub fn empty_list_label(filter: TaskFilter) -> &'static str {
    match filter {
        TaskFilter::Active => "Rien à faire pour le moment. Ajoute une tâche avec le bouton +.",
        TaskFilter::Backlog => "Le backlog est vide.",
        TaskFilter::Done => "Aucune tâche terminée pour le moment.",
        TaskFilter::Abandoned => "Aucune tâche abandonnée.",
    }
}

/// Returns the French sentence saying that `count` results are not shown.
pub fn hidden_results_label(count: usize) -> String {
    match count {
        1 => "1 autre résultat. Précise ta recherche.".to_owned(),
        count => format!("{count} autres résultats. Précise ta recherche."),
    }
}

/// Returns the French name of what a captured task still lacks.
pub fn missing_field_label(field: MissingField) -> &'static str {
    match field {
        MissingField::Day => "Quand ?",
    }
}

/// Returns the French sentence saying what was just done, next to the button undoing it.
pub fn undo_label(undo: &Undo) -> String {
    let (one, many) = match undo.action {
        UndoableAction::Abandoned => ("Abandonnée", "abandonnées"),
        UndoableAction::Finished => ("Terminée", "terminées"),
        UndoableAction::Picked => ("Ajoutée", "ajoutées"),
        UndoableAction::Kept => ("Gardée", "gardées"),
        UndoableAction::Postponed => ("Reportée", "reportées"),
    };
    match undo.previous.as_slice() {
        [task] => format!("{one} : {}", task.title.as_str()),
        tasks => format!("{} tâches {many}", tasks.len()),
    }
}

/// Returns the short French name of a step of the planning ritual.
pub fn ritual_step_label(step: RitualStep) -> &'static str {
    match step {
        RitualStep::Triage => "Trier",
        RitualStep::Leftovers => "Décider",
        RitualStep::Pick => "Choisir",
        RitualStep::TopTask => "L'essentiel",
    }
}

/// Returns the French sentence inviting to plan `day`, as read on `today`.
pub fn ritual_invitation_label(day: LocalDate, today: LocalDate) -> &'static str {
    if day > today {
        "Quelques clics pour préparer demain."
    } else {
        "Ta journée n'est pas encore planifiée."
    }
}

/// Returns the French text of the notification of a task planned at `time`.
pub fn task_reminder_label(time: TimeOfDay) -> String {
    format!("Prévue à {time}.")
}

/// Returns the French text of the end-of-day notification, with `undated` tasks without a date.
pub fn planning_reminder_label(undated: usize) -> String {
    match undated {
        0 => "Quelques clics suffisent.".to_owned(),
        1 => "1 tâche sans date attend un jour. Quelques clics suffisent.".to_owned(),
        count => format!("{count} tâches sans date attendent un jour. Quelques clics suffisent."),
    }
}

/// Returns what the user is told, in French, about the reminders on this device.
pub fn reminder_access_label(access: NotificationAccess) -> &'static str {
    match access {
        NotificationAccess::Undecided => {
            "Un rappel à l'heure de tes tâches, et le soir pour préparer demain ? \
             Il ne s'affiche que si Toron est ouvert dans un onglet."
        }
        NotificationAccess::Granted => {
            "Rappels activés sur cet appareil, tant que Toron est ouvert dans un onglet."
        }
        NotificationAccess::Denied => {
            "Rappels bloqués. Pour en recevoir, autorise les notifications de ce site dans les \
             réglages du navigateur."
        }
        NotificationAccess::Unavailable => {
            "Ce navigateur ne peut pas afficher de rappels. Essaie sur un ordinateur, avec une \
             adresse en https."
        }
    }
}

/// Returns how many tasks a planned day has, in French.
pub fn planned_tasks_label(count: usize) -> String {
    match count {
        0 => "Rien de prévu, journée libre.".to_owned(),
        1 => "1 tâche prévue.".to_owned(),
        count => format!("{count} tâches prévues."),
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

/// Returns the French message shown when an email address is rejected.
pub fn email_error_label(error: &EmailError) -> String {
    match error {
        EmailError::Empty => "L'adresse e-mail est obligatoire.".to_owned(),
        EmailError::TooLong { max } => {
            format!("L'adresse e-mail ne peut pas dépasser {max} caractères.")
        }
        EmailError::Malformed => "Cette adresse e-mail n'est pas valide.".to_owned(),
    }
}

/// Returns the French message shown when a password is rejected.
pub fn password_error_label(error: &PasswordError) -> String {
    match error {
        PasswordError::Empty => "Le mot de passe est obligatoire.".to_owned(),
        PasswordError::TooShort { min } => {
            format!("Le mot de passe doit contenir au moins {min} caractères.")
        }
        PasswordError::TooLong { max } => {
            format!("Le mot de passe ne peut pas dépasser {max} caractères.")
        }
    }
}

/// Returns the French message shown when signing up or in fails. It never says whether an
/// account exists for the address, like the backend.
pub fn auth_error_label(error: &AuthError, mode: AuthMode) -> String {
    match (error, mode) {
        (AuthError::InvalidCredentials, AuthMode::SignIn) => {
            "Adresse e-mail ou mot de passe incorrect.".to_owned()
        }
        (AuthError::InvalidCredentials, AuthMode::SignUp) => {
            "Impossible de créer ce compte. Si tu as déjà un compte, connecte-toi.".to_owned()
        }
        (
            AuthError::TooManyAttempts {
                retry_after_seconds: Some(seconds),
            },
            _,
        ) => {
            format!("Trop de tentatives. Réessaie dans {seconds} secondes.")
        }
        (
            AuthError::TooManyAttempts {
                retry_after_seconds: None,
            },
            _,
        ) => "Trop de tentatives. Réessaie dans quelques minutes.".to_owned(),
        (AuthError::Rejected, _) => "Ces informations ont été refusées par le serveur.".to_owned(),
        (AuthError::Unreachable, _) => {
            "Le serveur est injoignable. Vérifie ta connexion puis réessaie.".to_owned()
        }
        (AuthError::Unexpected, _) => "Une erreur inattendue est survenue.".to_owned(),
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
        | StoreError::Contribution(ContributionRepositoryError::Storage(error))
        | StoreError::Storage(error) => storage_error_label(error),
        StoreError::Database(DatabaseError::Unavailable) => {
            "La base de données locale est indisponible."
        }
        StoreError::Database(DatabaseError::Rejected { .. }) => {
            "La base de données locale a refusé une modification."
        }
        StoreError::Database(DatabaseError::InvalidRows) => {
            "Certaines données locales sont illisibles."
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
    fn labels_the_global_sync_state() {
        use crate::sync::{ConnectionStatus, QueueStatus};
        let state = |connected: bool, pending: u32, failed: u32| SyncState {
            connection: ConnectionStatus {
                connected,
                has_synced: true,
                ..ConnectionStatus::default()
            },
            queue: QueueStatus { pending, failed },
        };
        assert_eq!(sync_state_label(&state(true, 0, 0)), "À jour");
        assert_eq!(sync_state_label(&state(false, 0, 0)), "Hors ligne");
        assert_eq!(
            sync_state_label(&state(false, 1, 0)),
            "Hors ligne — 1 modification en attente"
        );
        assert_eq!(
            sync_state_label(&state(true, 3, 0)),
            "Synchronisation en cours — 3 modifications en attente"
        );
        assert_eq!(
            sync_state_label(&state(true, 0, 2)),
            "À jour — 2 modifications refusées"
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
    fn labels_every_priority() {
        for priority in TaskPriority::ALL {
            let label = task_priority_label(priority);
            assert_eq!(label.to_lowercase(), priority.as_str());
            assert!(task_priority_description(priority).starts_with(label));
        }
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
    fn labels_views_and_their_empty_lists() {
        for view in HomeView::ALL {
            assert!(!home_view_label(view).is_empty());
            if let HomeView::List(filter) = view {
                assert!(!empty_list_label(filter).is_empty());
            }
        }
        assert_eq!(home_view_label(HomeView::Today), "Aujourd'hui");
    }

    #[test]
    fn says_what_can_be_undone() {
        let undo = |previous| Undo {
            action: UndoableAction::Abandoned,
            previous,
        };
        let task = crate::models::test_task("Lire");
        assert_eq!(undo_label(&undo(vec![task.clone()])), "Abandonnée : Lire");
        let both = vec![task.clone(), task];
        assert_eq!(undo_label(&undo(both)), "2 tâches abandonnées");
    }

    #[test]
    fn counts_undated_tasks() {
        assert_eq!(undated_tasks_label(1), "1 tâche sans date");
        assert_eq!(undated_tasks_label(3), "3 tâches sans date");
    }

    #[test]
    fn says_that_reminders_need_an_open_tab() {
        for access in [NotificationAccess::Undecided, NotificationAccess::Granted] {
            assert!(reminder_access_label(access).contains("ouvert dans un onglet"));
        }
        assert!(planning_reminder_label(3).starts_with("3 tâches sans date"));
        assert!(!planning_reminder_label(0).contains("sans date"));
    }

    #[test]
    fn auth_errors_never_say_whether_the_account_exists() {
        let sign_in = auth_error_label(&AuthError::InvalidCredentials, AuthMode::SignIn);
        assert_eq!(sign_in, "Adresse e-mail ou mot de passe incorrect.");
        let sign_up = auth_error_label(&AuthError::InvalidCredentials, AuthMode::SignUp);
        assert!(!sign_up.contains("existe"), "{sign_up}");
    }

    #[test]
    fn labels_rate_limits_with_their_delay() {
        assert_eq!(
            auth_error_label(
                &AuthError::TooManyAttempts {
                    retry_after_seconds: Some(30)
                },
                AuthMode::SignIn
            ),
            "Trop de tentatives. Réessaie dans 30 secondes."
        );
    }

    #[test]
    fn labels_password_errors() {
        assert_eq!(
            password_error_label(&PasswordError::TooShort { min: 12 }),
            "Le mot de passe doit contenir au moins 12 caractères."
        );
    }
}
