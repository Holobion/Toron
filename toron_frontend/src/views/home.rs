use crate::{
    components::{
        labels::{empty_list_label, store_error_label},
        LegacyImportOffer, QuickCapture, TaskFilterBar, TaskList,
    },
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
    let filter = store.filter();
    let tasks = filter.select(store.tasks());

    rsx! {
        section { id: "tasks",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{store_error_label(&error)}" }
            }
            LegacyImportOffer {}
            h2 { "Mes tâches" }
            TaskFilterBar { selected: filter, on_select: move |next| store.set_filter(next) }
            TaskList {
                tasks,
                today: store.today(),
                empty_message: empty_list_label(filter).to_owned(),
                on_select: move |task: Task| {
                    navigator.push(Route::TaskPage { id: task.id });
                },
                on_toggle: move |task: Task| store.toggle_done(&task.id),
            }
            QuickCapture { today: store.today(), on_add: move |task| store.add_task(task) }
        }
    }
}
