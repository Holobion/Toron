use crate::{
    components::{
        badge::Badge,
        button::{Button, ButtonVariant},
        card::{Card, CardContent, CardHeader, CardTitle},
        labels::{status_action_label, sync_status_label},
        schedule_labels::schedule_label,
        CarriedOverBadge, TaskEditForm, TaskPriorityBadge, TaskStatusBadge, ToDeepenButton,
    },
    models::{DaySlot, LocalDate, Task, TaskEdit},
};
use dioxus::prelude::*;

/// Renders the detail view of `task` (title, schedule as read on `today`, status, sync status). The back button calls `on_back`,
/// the action button calls `on_advance` to move the task to its next status, the today button, offered when the task is open and not already among today's, calls `on_assign_today`, the abandon button, offered while the task is open, calls `on_abandon`, the button marking an open task "to deepen" or removing that mark calls `on_toggle_to_deepen`, the button bringing an abandoned task back calls `on_resume`, the edit form calls `on_edit`
/// with the new values, and the delete button asks for a confirmation before calling `on_delete`. `children` are shown at the bottom of the card.
#[component]
pub fn TaskDetail(
    task: Task,
    today: LocalDate,
    on_back: EventHandler<()>,
    on_advance: EventHandler<()>,
    on_assign_today: EventHandler<()>,
    on_toggle_to_deepen: EventHandler<()>,
    on_abandon: EventHandler<()>,
    on_resume: EventHandler<()>,
    on_edit: EventHandler<TaskEdit>,
    on_delete: EventHandler<()>,
    children: Element,
) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut is_confirming_delete = use_signal(|| false);
    rsx! {
        div { class: "task-detail-view",
            Button {
                variant: ButtonVariant::Outline,
                class: "task-detail-back",
                aria_label: "Retour aux tâches",
                onclick: move |_| on_back.call(()),
                "← Retour"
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
                    p { class: "task-detail-schedule",
                        strong { "Quand : " }
                        "{schedule_label(task.schedule, today)} "
                        CarriedOverBadge { task: task.clone(), today }
                    }
                    p { class: "task-detail-priority",
                        strong { "Priorité : " }
                        TaskPriorityBadge { priority: task.priority }
                    }
                    p {
                        strong { "État : " }
                        TaskStatusBadge { status: task.status }
                    }
                    if task.is_abandoned() {
                        p { class: "task-abandoned", "Tu as abandonné cette tâche." }
                        Button {
                            class: "task-resume",
                            onclick: move |_| on_resume.call(()),
                            "Reprendre"
                        }
                    } else {
                        Button {
                            class: "task-detail-advance",
                            onclick: move |_| on_advance.call(()),
                            "{status_action_label(task.status)}"
                        }
                    }
                    if task.is_open() && DaySlot::of(&task, today) != Some(DaySlot::Today) {
                        Button {
                            class: "task-assign-today",
                            variant: ButtonVariant::Outline,
                            onclick: move |_| on_assign_today.call(()),
                            "Faire aujourd'hui"
                        }
                    }
                    if task.is_open() {
                        ToDeepenButton { task: task.clone(), on_toggle: on_toggle_to_deepen }
                        Button {
                            class: "task-abandon",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_abandon.call(()),
                            "Abandonner"
                        }
                    }
                    if is_confirming_delete() {
                        div { class: "task-delete-confirmation", role: "alertdialog",
                            p { "Supprimer cette tâche ?" }
                            Button {
                                class: "task-delete-confirm",
                                variant: ButtonVariant::Destructive,
                                onclick: move |_| on_delete.call(()),
                                "Confirmer"
                            }
                            Button {
                                class: "task-delete-cancel",
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| is_confirming_delete.set(false),
                                "Annuler"
                            }
                        }
                    } else {
                        Button {
                            class: "task-delete",
                            variant: ButtonVariant::Destructive,
                            onclick: move |_| is_confirming_delete.set(true),
                            "Supprimer"
                        }
                    }
                    p {
                        strong { "Synchronisation : " }
                        Badge { "{sync_status_label(&task.sync_status)}" }
                    }
                    {children}
                }
                }
            }
        }
    }
}
