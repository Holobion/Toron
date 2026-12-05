use crate::{
    components::{labels::repository_error_label, TaskDetail},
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

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{repository_error_label(&error)}" }
            }
            if let Some(task) = task {
                TaskDetail {
                    task: task.clone(),
                    on_back: move |_| {
                        navigator.push(Route::Home {});
                    },
                    on_advance: {
                        let id = id.clone();
                        move |_| store.advance(&id)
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
                        move |(title, description)| store.edit_task(&id, title, description)
                    },
                }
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
