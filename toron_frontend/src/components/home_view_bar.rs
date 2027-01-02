use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::home_view_label,
    },
    models::HomeView,
};
use dioxus::prelude::*;

/// A row of buttons, one per view of `views`; the `selected` one, if any, is highlighted and pressing another calls `on_select`.
#[component]
pub fn HomeViewBar(
    views: Vec<HomeView>,
    selected: Option<HomeView>,
    on_select: EventHandler<HomeView>,
) -> Element {
    rsx! {
        div { class: "task-filter-bar", role: "group", aria_label: "Filtrer les tâches",
            for view in views {
                Button {
                    key: "{home_view_label(view)}",
                    class: "task-filter",
                    variant: if Some(view) == selected { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    aria_pressed: Some(view) == selected,
                    onclick: move |_| on_select.call(view),
                    "{home_view_label(view)}"
                }
            }
        }
    }
}
