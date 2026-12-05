use crate::{
    components::{TaskDetail, TaskList},
    models::Task,
    repositories::MockTaskRepository,
    services::{SequentialIdGenerator, SystemClock, TaskService},
};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    let task_service = use_signal(|| {
        TaskService::new(
            MockTaskRepository::with_seed_data(),
            SequentialIdGenerator::default(),
            SystemClock,
        )
    });
    let tasks = task_service.read().list().unwrap_or_default();
    let mut selected_task = use_signal(|| None::<Task>);

    rsx! {
        section { id: "tasks",
            if let Some(task) = selected_task() {
                TaskDetail { task, on_back: move |_| selected_task.set(None) }
            } else {
                h2 { "Mes tâches" }
                TaskList {
                    tasks,
                    on_select: move |task| selected_task.set(Some(task)),
                }
            }
        }
    }
}
