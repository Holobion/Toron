use crate::{
    components::{
        button::{Button, ButtonVariant},
        PlanningTask,
    },
    models::{LocalDate, Task, TaskId},
};
use dioxus::prelude::*;

/// How many suggestions are shown at first, to keep the choice light.
const SHOWN_AT_FIRST: usize = 5;

/// Suggested `tasks`, the best first, as read on `today`. Adding one to the day calls `on_pick`.
#[component]
pub fn SuggestionList(
    tasks: Vec<Task>,
    today: LocalDate,
    on_pick: EventHandler<TaskId>,
) -> Element {
    let mut is_expanded = use_signal(|| false);
    let shown = if is_expanded() {
        tasks.len()
    } else {
        SHOWN_AT_FIRST
    };
    let hidden_count = tasks.len().saturating_sub(shown);
    rsx! {
        ul { class: "suggestion-list",
            for task in tasks.into_iter().take(shown) {
                li {
                    key: "{task.id}",
                    class: "suggestion-item",
                    aria_label: "{task.title.as_str()}",
                    PlanningTask { task: task.clone(), today }
                    Button {
                        class: "suggestion-pick",
                        variant: ButtonVariant::Outline,
                        aria_label: "Ajouter : {task.title.as_str()}",
                        onclick: move |_| on_pick.call(task.id.clone()),
                        "Ajouter"
                    }
                }
            }
        }
        if hidden_count > 0 {
            Button {
                class: "suggestion-more",
                variant: ButtonVariant::Ghost,
                onclick: move |_| is_expanded.set(true),
                "Voir les autres ({hidden_count})"
            }
        }
    }
}
