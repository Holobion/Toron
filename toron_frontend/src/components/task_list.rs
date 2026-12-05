use crate::{
    components::{labels::sync_status_label, TaskStatusBadge},
    models::Task,
};
use dioxus::prelude::*;

/// Renders the task list; selecting a task (click or Enter) calls `on_select` with it,
/// and clicking its checkbox calls `on_toggle` with it instead.
#[component]
pub fn TaskList(
    tasks: Vec<Task>,
    on_select: EventHandler<Task>,
    on_toggle: EventHandler<Task>,
) -> Element {
    rsx! {
        if tasks.is_empty() {
            p { "Aucune tâche pour le moment." }
        } else {
            ul {
                for task in tasks {
                    li {
                        key: "{task.id}",
                        class: "task-item",
                        tabindex: "0",
                        role: "button",
                        onclick: {
                            let task = task.clone();
                            move |_| on_select.call(task.clone())
                        },
                        onkeydown: {
                            let task = task.clone();
                            move |event: KeyboardEvent| {
                                if event.key() == Key::Enter {
                                    on_select.call(task.clone());
                                }
                            }
                        },
                        input {
                            r#type: "checkbox",
                            checked: task.status.is_done(),
                            aria_label: "Terminer {task.title.as_str()}",
                            onclick: {
                                let task = task.clone();
                                move |event: MouseEvent| {
                                    event.stop_propagation();
                                    on_toggle.call(task.clone());
                                }
                            },
                            onkeydown: |event: KeyboardEvent| event.stop_propagation(),
                        }
                        span { class: if task.status.is_done() { "task-title task-done" } else { "task-title" }, " {task.title.as_str()}" }
                        TaskStatusBadge { status: task.status }
                        small { " — {sync_status_label(&task.sync_status)}" }
                    }
                }
            }
        }
    }
}
