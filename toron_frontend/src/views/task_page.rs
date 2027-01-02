use crate::{
    components::{labels::store_error_label, ActivityLog, TaskDetail},
    models::TaskId,
    state::use_task_store,
    Route,
};
use dioxus::prelude::*;

/// The page of the task `id`, shown at `/tasks/:id`; unknown or deleted ids show a "not found" message.
#[component]
pub fn TaskPage(id: TaskId) -> Element {
    let store = use_task_store();
    let navigator = use_navigator();
    let task = store.tasks().into_iter().find(|task| task.id == id);
    let loaded = store.is_loaded();

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{store_error_label(&error)}" }
            }
            if let Some(task) = task {
                TaskDetail {
                    task: task.clone(),
                    today: store.today(),
                    on_back: move |_| {
                        navigator.push(Route::Home {});
                    },
                    on_advance: {
                        let id = id.clone();
                        move |_| store.advance(&id)
                    },
                    on_assign_today: {
                        let id = id.clone();
                        move |_| store.assign_to_today(&id)
                    },
                    on_toggle_to_deepen: {
                        let id = id.clone();
                        move |_| store.toggle_to_deepen(&id)
                    },
                    on_abandon: {
                        let id = id.clone();
                        move |_| store.abandon_task(&id)
                    },
                    on_resume: {
                        let id = id.clone();
                        move |_| store.resume_task(&id)
                    },
                    on_delete: {
                        let id = id.clone();
                        move |_| {
                            store.delete_task(&id);
                            navigator.push(Route::Home {});
                        }
                    },
                    on_edit: {
                        let id = id.clone();
                        move |edit| store.edit_task(&id, edit)
                    },
                    ActivityLog {
                        entries: store.contributions_for(&id),
                        on_add: {
                            let id = id.clone();
                            move |content| store.add_contribution(&id, content)
                        },
                    }
                }
            } else if !loaded {
                p { class: "task-loading", role: "status", "Chargement…" }
            } else {
                div { class: "task-not-found",
                    h2 { "Tâche introuvable" }
                    p { "Cette tâche n'existe pas ou a été supprimée." }
                    Link { to: Route::Home {}, "Retour aux tâches" }
                }
            }
        }
    }
}
