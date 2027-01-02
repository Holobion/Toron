use crate::{
    components::{
        badge::{Badge, BadgeVariant},
        schedule_labels::day_label,
    },
    models::{LocalDate, Task},
};
use dioxus::prelude::*;

/// Says since when `task` is being carried over, as read on `today`; nothing when it is not.
#[component]
pub fn CarriedOverBadge(task: Task, today: LocalDate) -> Element {
    rsx! {
        if let Some(first_day) = task.carried_over_from() {
            Badge { class: "task-carried-over", variant: BadgeVariant::Outline,
                "Reporté depuis {day_label(first_day, today)}"
            }
        }
    }
}
