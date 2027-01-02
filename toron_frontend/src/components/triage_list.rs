use crate::{
    components::{
        badge::{Badge, BadgeVariant},
        button::{Button, ButtonVariant},
        labels::missing_field_label,
        schedule_labels::schedule_label,
        DayChoice, PrioritySelect, ToDeepenButton,
    },
    models::{LocalDate, Task, TaskId, TaskPriority, TaskSchedule},
};
use dioxus::prelude::*;

/// What the user can decide about a captured task; each handler receives the id of the task.
#[derive(Clone, Copy, PartialEq)]
pub struct TriageActions {
    pub on_schedule: EventHandler<(TaskId, TaskSchedule)>,
    pub on_prioritize: EventHandler<(TaskId, TaskPriority)>,
    pub on_toggle_to_deepen: EventHandler<TaskId>,
    pub on_abandon: EventHandler<TaskId>,
}

/// The captured `tasks` to sort, as read on `today`, each with its editors in place. What a task
/// still lacks is highlighted.
#[component]
pub fn TriageList(tasks: Vec<Task>, today: LocalDate, actions: TriageActions) -> Element {
    rsx! {
        ul { class: "triage-list",
            for task in tasks {
                TriageItem { key: "{task.id}", task, today, actions }
            }
        }
    }
}

/// One task of a [`TriageList`].
#[component]
fn TriageItem(task: Task, today: LocalDate, actions: TriageActions) -> Element {
    let missing = task.missing_fields();
    let title = task.title.as_str();
    rsx! {
        li {
            class: "triage-item",
            "data-complete": missing.is_empty(),
            aria_label: "{title}",
            p { class: "planning-item-title",
                "{title}"
                for field in missing.iter().copied() {
                    Badge {
                        key: "{missing_field_label(field)}",
                        class: "triage-missing",
                        variant: BadgeVariant::Outline,
                        "{missing_field_label(field)}"
                    }
                }
                if missing.is_empty() {
                    span { class: "task-schedule", "{schedule_label(task.schedule, today)}" }
                }
            }
            DayChoice {
                schedule: task.schedule,
                today,
                on_choose: {
                    let id = task.id.clone();
                    move |schedule| actions.on_schedule.call((id.clone(), schedule))
                },
            }
            PrioritySelect {
                priority: task.priority,
                on_select: {
                    let id = task.id.clone();
                    move |priority| actions.on_prioritize.call((id.clone(), priority))
                },
            }
            ToDeepenButton {
                task: task.clone(),
                on_toggle: {
                    let id = task.id.clone();
                    move |_| actions.on_toggle_to_deepen.call(id.clone())
                },
            }
            Button {
                class: "triage-abandon",
                variant: ButtonVariant::Ghost,
                aria_label: "Abandonner : {title}",
                onclick: {
                    let id = task.id.clone();
                    move |_| actions.on_abandon.call(id.clone())
                },
                "Abandonner"
            }
        }
    }
}
