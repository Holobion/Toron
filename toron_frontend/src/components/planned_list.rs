use crate::{
    components::{schedule_labels::schedule_label, TaskPriorityBadge, ToDeepenBadge},
    models::{LocalDate, Task, TaskSchedule},
};
use dioxus::prelude::*;

/// The title, priority and moment of `task`, as read on `today`, on one line of a planning list.
#[component]
pub fn PlanningTask(task: Task, today: LocalDate) -> Element {
    rsx! {
        span { class: "planning-item-title",
            "{task.title.as_str()}"
            TaskPriorityBadge { priority: task.priority }
            ToDeepenBadge { task: task.clone() }
            if task.schedule != TaskSchedule::Whenever {
                span { class: "task-schedule", "{schedule_label(task.schedule, today)}" }
            }
        }
    }
}

/// The `tasks` already planned for the day, as read on `today`.
#[component]
pub fn PlannedList(tasks: Vec<Task>, today: LocalDate) -> Element {
    rsx! {
        ul { class: "planned-list",
            for task in tasks {
                li { key: "{task.id}", class: "planned-item",
                    PlanningTask { task, today }
                }
            }
        }
    }
}
