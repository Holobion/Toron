use crate::{
    components::{
        badge::Badge,
        button::{Button, ButtonSize, ButtonVariant},
        card::{Card, CardContent, CardHeader, CardTitle},
        labels::{status_action_label, sync_status_label},
        TaskStatusBadge,
    },
    models::Task,
};
use dioxus::prelude::*;

/// Renders the detail view of `task` (title, status, sync status). The back button calls `on_back`,
/// and the action button calls `on_advance` to move the task to its next status.
#[component]
pub fn TaskDetail(task: Task, on_back: EventHandler<()>, on_advance: EventHandler<()>) -> Element {
    rsx! {
        div { class: "task-detail-view",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "task-detail-back",
                aria_label: "Retour aux tâches",
                onclick: move |_| on_back.call(()),
                "<"
            }
            Card { class: "task-detail-card",
                CardHeader {
                    CardTitle { "{task.title.as_str()}" }
                }
                CardContent {
                    p {
                        strong { "État : " }
                        TaskStatusBadge { status: task.status }
                    }
                    Button {
                        class: "task-detail-advance",
                        onclick: move |_| on_advance.call(()),
                        "{status_action_label(task.status)}"
                    }
                    p {
                        strong { "Synchronisation : " }
                        Badge { "{sync_status_label(&task.sync_status)}" }
                    }
                }
            }
        }
    }
}
