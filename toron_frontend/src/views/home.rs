use crate::{
    components::{labels::repository_error_label, QuickCapture, TaskDetail, TaskList},
    models::TaskId,
    state::use_task_store,
};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    let store = use_task_store();
    let mut selected_id = use_signal(|| None::<TaskId>);
    let tasks = store.tasks();
    let selected_task =
        selected_id().and_then(|id| tasks.iter().find(|task| task.id == id).cloned());

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{repository_error_label(&error)}" }
            }
            if let Some(task) = selected_task {
                TaskDetail {
                    task: task.clone(),
                    on_back: move |_| selected_id.set(None),
                    on_advance: {
                        let id = task.id.clone();
                        move |_| store.advance(&id)
                    },
                    on_delete: {
                        let id = task.id.clone();
                        move |_| store.delete_task(&id)
                    },
                    on_edit: {
                        let id = task.id.clone();
                        move |(title, description)| store.edit_task(&id, title, description)
                    },
                }
            } else {
                h2 { "Mes tâches" }
                TaskList {
                    tasks,
                    on_select: move |task: crate::models::Task| selected_id.set(Some(task.id)),
                    on_toggle: move |task: crate::models::Task| store.toggle_done(&task.id),
                }
                QuickCapture { on_add: move |title| store.add_task(title) }
            }
        }
    }
}
