use crate::{
    components::badge::{Badge, BadgeVariant},
    models::Task,
};
use dioxus::prelude::*;

/// Says that `task` is to deepen; nothing when it is not.
#[component]
pub fn ToDeepenBadge(task: Task) -> Element {
    rsx! {
        if task.is_to_deepen() {
            Badge { class: "task-to-deepen", variant: BadgeVariant::Outline, "À approfondir" }
        }
    }
}
