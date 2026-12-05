use crate::{
    components::{
        badge::{Badge, BadgeVariant},
        labels::task_status_label,
    },
    models::TaskStatus,
};
use dioxus::prelude::*;

/// Renders `status` as a coloured badge with its French label.
#[component]
pub fn TaskStatusBadge(status: TaskStatus) -> Element {
    let variant = match status {
        TaskStatus::Backlog => BadgeVariant::Outline,
        TaskStatus::Todo => BadgeVariant::Secondary,
        TaskStatus::Doing => BadgeVariant::Primary,
        TaskStatus::Done => BadgeVariant::Outline,
    };
    rsx! {
        Badge { variant, class: "status-badge", "{task_status_label(status)}" }
    }
}
