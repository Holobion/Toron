use crate::{
    components::labels::{task_priority_description, task_priority_label},
    models::TaskPriority,
};
use dioxus::prelude::*;

/// Renders `priority` as a short label ("P1"), more visible the more important it is.
#[component]
pub fn TaskPriorityBadge(priority: TaskPriority) -> Element {
    rsx! {
        span {
            class: "task-priority",
            "data-priority": priority.as_str(),
            title: "Priorité {task_priority_description(priority)}",
            "{task_priority_label(priority)}"
        }
    }
}
