use crate::{
    components::{
        button::{Button, ButtonVariant},
        schedule_labels::{day_label, schedule_label},
        CarriedOverBadge, TaskPriorityBadge,
    },
    models::{LocalDate, Task, TaskId},
};
use dioxus::prelude::*;

/// What the user can decide about an unfinished task; each handler receives the id of the task.
#[derive(Clone, Copy, PartialEq)]
pub struct LeftoverActions {
    pub on_finish: EventHandler<TaskId>,
    pub on_keep: EventHandler<TaskId>,
    pub on_postpone: EventHandler<TaskId>,
    pub on_abandon: EventHandler<TaskId>,
}

/// The unfinished `tasks` of previous days, as read on `today`, to keep for `day`, postpone or
/// abandon in one press each.
#[component]
pub fn LeftoverList(
    tasks: Vec<Task>,
    today: LocalDate,
    day: LocalDate,
    actions: LeftoverActions,
) -> Element {
    rsx! {
        ul { class: "leftover-list",
            for task in tasks {
                LeftoverItem { key: "{task.id}", task, today, day, actions }
            }
        }
    }
}

/// One task of a [`LeftoverList`].
#[component]
fn LeftoverItem(task: Task, today: LocalDate, day: LocalDate, actions: LeftoverActions) -> Element {
    let title = task.title.as_str();
    let on_press = |handler: EventHandler<TaskId>| {
        let id = task.id.clone();
        move |_| handler.call(id.clone())
    };
    rsx! {
        li { class: "leftover-item", aria_label: "{title}",
            p { class: "planning-item-title",
                "{title}"
                TaskPriorityBadge { priority: task.priority }
                span { class: "task-schedule", "{schedule_label(task.schedule, today)}" }
                CarriedOverBadge { task: task.clone(), today }
            }
            Button {
                class: "leftover-keep",
                onclick: on_press(actions.on_keep),
                "Garder pour {day_label(day, today)}"
            }
            Button {
                class: "leftover-postpone",
                variant: ButtonVariant::Outline,
                onclick: on_press(actions.on_postpone),
                "Reporter d'une semaine"
            }
            Button {
                class: "leftover-finish",
                variant: ButtonVariant::Ghost,
                onclick: on_press(actions.on_finish),
                "C'est fait"
            }
            Button {
                class: "leftover-abandon",
                variant: ButtonVariant::Ghost,
                onclick: on_press(actions.on_abandon),
                "Abandonner"
            }
        }
    }
}
