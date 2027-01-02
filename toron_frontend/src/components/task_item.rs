use crate::{
    components::{
        badge::{Badge, BadgeVariant},
        button::{Button, ButtonVariant},
        labels::sync_status_label,
        schedule_labels::schedule_label,
        CarriedOverBadge, TaskPriorityBadge, TaskStatusBadge, ToDeepenBadge,
    },
    models::{DaySlot, LocalDate, Task, TaskSchedule},
};
use dioxus::prelude::*;

/// One task of a list, as read on `today`. Selecting it (click, Enter or Space) calls `on_select`,
/// its checkbox, absent when the task is abandoned, calls `on_toggle`, and its button, offered
/// when the task is open and not already
/// among today's, calls `on_assign`. `children` are shown under the task. `is_top` marks the most important task of the day. The arrow keys move the focus between the tasks of the page.
#[component]
pub fn TaskItem(
    task: Task,
    today: LocalDate,
    is_top: bool,
    on_select: EventHandler<()>,
    on_toggle: EventHandler<()>,
    on_assign: EventHandler<()>,
    children: Element,
) -> Element {
    let is_done = task.status.is_done();
    rsx! {
        li {
            class: "task-item",
            "data-top": is_top,
            tabindex: "0",
            role: "button",
            onclick: move |_| on_select.call(()),
            onkeydown: move |event: KeyboardEvent| {
                match event.key() {
                    Key::Enter => on_select.call(()),
                    Key::Character(text) if text == " " => {
                        event.prevent_default();
                        on_select.call(());
                    }
                    Key::ArrowDown => move_focus(1),
                    Key::ArrowUp => move_focus(-1),
                    _ => {}
                }
            },
            if task.is_abandoned() {
                span { class: "task-abandoned-mark", aria_hidden: true, "–" }
            } else {
                input {
                    r#type: "checkbox",
                    checked: is_done,
                    aria_label: "Terminer {task.title.as_str()}",
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        on_toggle.call(());
                    },
                    onkeydown: |event: KeyboardEvent| event.stop_propagation(),
                }
            }
            span { class: if is_done { "task-title task-done" } else { "task-title" }, "{task.title.as_str()}" }
            div { class: "task-meta",
                if is_top {
                    Badge { class: "task-top", variant: BadgeVariant::Outline, "La plus importante" }
                }
                TaskPriorityBadge { priority: task.priority }
                TaskStatusBadge { status: task.status }
                if task.is_late(today) {
                    Badge { variant: BadgeVariant::Destructive, class: "task-late", "En retard" }
                }
                CarriedOverBadge { task: task.clone(), today }
                ToDeepenBadge { task: task.clone() }
                if task.schedule != TaskSchedule::Whenever {
                    span { class: "task-schedule", "{schedule_label(task.schedule, today)}" }
                }
                small { "{sync_status_label(&task.sync_status)}" }
                if task.is_open() && DaySlot::of(&task, today) != Some(DaySlot::Today) {
                    Button {
                        class: "task-assign-today",
                        variant: ButtonVariant::Outline,
                        aria_label: "Faire aujourd'hui : {task.title.as_str()}",
                        onclick: move |event: MouseEvent| {
                            event.stop_propagation();
                            on_assign.call(());
                        },
                        onkeydown: |event: KeyboardEvent| event.stop_propagation(),
                        "Faire aujourd'hui"
                    }
                }
            }
            {children}
        }
    }
}

/// Moves the focus from the focused task to the one `step` places further on the page, if any.
fn move_focus(step: i32) {
    document::eval(&format!(
        "const items = [...document.querySelectorAll('.task-item')];
         items[items.indexOf(document.activeElement) + {step}]?.focus();"
    ));
}
