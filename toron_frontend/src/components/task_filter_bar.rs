use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::task_filter_label,
    },
    models::TaskFilter,
};
use dioxus::prelude::*;

/// A row of buttons, one per [`TaskFilter`]; the `selected` one is highlighted and pressing another calls `on_select`.
#[component]
pub fn TaskFilterBar(selected: TaskFilter, on_select: EventHandler<TaskFilter>) -> Element {
    rsx! {
        div { class: "task-filter-bar", role: "group", aria_label: "Filtrer les tâches",
            for filter in TaskFilter::ALL {
                Button {
                    key: "{task_filter_label(filter)}",
                    class: "task-filter",
                    variant: if filter == selected { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    aria_pressed: filter == selected,
                    onclick: move |_| on_select.call(filter),
                    "{task_filter_label(filter)}"
                }
            }
        }
    }
}
