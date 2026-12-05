use crate::{components::labels::sync_status_label, models::Task};
use dioxus::prelude::*;

/// Renders the task list; selecting a task (click or Enter) calls `on_select` with it.
#[component]
pub fn TaskList(tasks: Vec<Task>, on_select: EventHandler<Task>) -> Element {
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
                            disabled: true,
                        }
                        span { " {task.title.as_str()}" }
                        small { " — {sync_status_label(&task.sync_status)}" }
                    }
                }
            }
        }
    }
}
