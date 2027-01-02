use crate::{
    components::{
        labels::sync_status_label, schedule_labels::schedule_label, TaskPriorityBadge,
        TaskStatusBadge,
    },
    models::{LocalDate, Task, TaskSchedule},
};
use dioxus::prelude::*;

/// Renders the task list, or `empty_message` when there is none. Selecting a task (click, Enter or Space)
/// calls `on_select` with it; clicking its checkbox calls `on_toggle` with it instead.
/// Schedules are written as read on `today`. The arrow keys move the focus to the previous or next task.
#[component]
pub fn TaskList(
    tasks: Vec<Task>,
    today: LocalDate,
    empty_message: String,
    on_select: EventHandler<Task>,
    on_toggle: EventHandler<Task>,
) -> Element {
    rsx! {
        if tasks.is_empty() {
            p { class: "task-list-empty", "{empty_message}" }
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
                                match event.key() {
                                    Key::Enter => on_select.call(task.clone()),
                                    Key::Character(text) if text == " " => {
                                        event.prevent_default();
                                        on_select.call(task.clone());
                                    }
                                    Key::ArrowDown => focus_neighbour("next"),
                                    Key::ArrowUp => focus_neighbour("previous"),
                                    _ => {}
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
                        TaskPriorityBadge { priority: task.priority }
                        TaskStatusBadge { status: task.status }
                        if task.schedule != TaskSchedule::Whenever {
                            span { class: "task-schedule", "{schedule_label(task.schedule, today)}" }
                        }
                        small { " — {sync_status_label(&task.sync_status)}" }
                    }
                }
            }
        }
    }
}

/// Moves the focus to the `next` or `previous` sibling of the focused element.
fn focus_neighbour(direction: &str) {
    document::eval(&format!(
        "document.activeElement?.{direction}ElementSibling?.focus();"
    ));
}
