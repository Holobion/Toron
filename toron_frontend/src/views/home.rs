use crate::{
    components::{labels::repository_error_label, QuickCapture, TaskList},
    models::Task,
    state::use_task_store,
    Route,
};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    let store = use_task_store();
    let navigator = use_navigator();
    let tasks = store.tasks();

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{repository_error_label(&error)}" }
            }
            h2 { "Mes tâches" }
            TaskList {
                tasks,
                on_select: move |task: Task| {
                    navigator.push(Route::TaskPage { id: task.id });
                },
                on_toggle: move |task: Task| store.toggle_done(&task.id),
            }
            QuickCapture { on_add: move |title| store.add_task(title) }
        }
    }
}
