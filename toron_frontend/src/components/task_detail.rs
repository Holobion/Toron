use crate::{
    components::{
        badge::Badge,
        button::{Button, ButtonSize, ButtonVariant},
        card::{Card, CardContent, CardHeader, CardTitle},
        labels::{status_action_label, sync_status_label},
        TaskEditForm, TaskStatusBadge,
    },
    models::{Task, TaskDescription, TaskTitle},
};
use dioxus::prelude::*;

/// Renders the detail view of `task` (title, status, sync status). The back button calls `on_back`,
/// the action button calls `on_advance` to move the task to its next status, and the edit form calls `on_edit`
/// with the new title and description.
#[component]
pub fn TaskDetail(
    task: Task,
    on_back: EventHandler<()>,
    on_advance: EventHandler<()>,
    on_edit: EventHandler<(TaskTitle, TaskDescription)>,
) -> Element {
    let mut is_editing = use_signal(|| false);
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
                if is_editing() {
                    CardContent {
                        TaskEditForm {
                            task: task.clone(),
                            on_save: move |edited| {
                                on_edit.call(edited);
                                is_editing.set(false);
                            },
                            on_cancel: move |_| is_editing.set(false),
                        }
                    }
                } else {
                CardHeader {
                    CardTitle { "{task.title.as_str()}" }
                }
                CardContent {
                    if !task.description.as_str().is_empty() {
                        p { class: "task-detail-description", "{task.description.as_str()}" }
                    }
                    Button {
                        class: "task-detail-edit",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| is_editing.set(true),
                        "Modifier"
                    }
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
}
