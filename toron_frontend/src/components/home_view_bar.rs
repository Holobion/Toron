use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::home_view_label,
    },
    models::HomeView,
};
use dioxus::prelude::*;

/// A row of buttons, one per [`HomeView`]; the `selected` one is highlighted and pressing another calls `on_select`.
#[component]
pub fn HomeViewBar(selected: HomeView, on_select: EventHandler<HomeView>) -> Element {
    rsx! {
        div { class: "task-filter-bar", role: "group", aria_label: "Filtrer les tâches",
            for view in HomeView::ALL {
                Button {
                    key: "{home_view_label(view)}",
                    class: "task-filter",
                    variant: if view == selected { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    aria_pressed: view == selected,
                    onclick: move |_| on_select.call(view),
                    "{home_view_label(view)}"
                }
            }
        }
    }
}
