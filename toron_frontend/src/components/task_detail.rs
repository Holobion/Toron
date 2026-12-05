use crate::{
    components::{
        badge::Badge,
        button::{Button, ButtonSize, ButtonVariant},
        card::{Card, CardContent, CardHeader, CardTitle},
        labels::{sync_status_label, task_status_label},
    },
    models::Task,
};
use dioxus::prelude::*;

/// Renders the detail view of `task` (title, status, sync status) with a back button that calls `on_back`.
#[component]
pub fn TaskDetail(task: Task, on_back: EventHandler<()>) -> Element {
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
                        "{task_status_label(task.status)}"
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
