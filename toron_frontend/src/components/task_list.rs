use crate::{
    components::TaskItem,
    models::{LocalDate, Task, TaskId},
};
use dioxus::prelude::*;

/// What the user can do with a task of a list; each handler receives the id of the task.
#[derive(Clone, Copy, PartialEq)]
pub struct TaskListActions {
    pub on_select: EventHandler<TaskId>,
    pub on_toggle: EventHandler<TaskId>,
    pub on_assign_today: EventHandler<TaskId>,
}

/// Renders `tasks` as read on `today`, or `empty_message` when there is none.
#[component]
pub fn TaskList(
    tasks: Vec<Task>,
    today: LocalDate,
    empty_message: String,
    actions: TaskListActions,
) -> Element {
    rsx! {
        if tasks.is_empty() {
            p { class: "task-list-empty", "{empty_message}" }
        } else {
            ul {
                for task in tasks {
                    TaskItem {
                        key: "{task.id}",
                        task: task.clone(),
                        today,
                        on_select: {
                            let id = task.id.clone();
                            move |_| actions.on_select.call(id.clone())
                        },
                        on_toggle: {
                            let id = task.id.clone();
                            move |_| actions.on_toggle.call(id.clone())
                        },
                        on_assign: move |_| actions.on_assign_today.call(task.id.clone()),
                    }
                }
            }
        }
    }
}
