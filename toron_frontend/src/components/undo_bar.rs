use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::undo_label,
    },
    state::Undo,
};
use dioxus::prelude::*;

/// Says what was just done and offers to undo it, which calls `on_undo`.
#[component]
pub fn UndoBar(undo: Undo, on_undo: EventHandler<()>) -> Element {
    rsx! {
        div { class: "undo-bar", role: "status",
            span { class: "undo-message", "{undo_label(&undo)}" }
            Button {
                class: "undo-button",
                variant: ButtonVariant::Outline,
                onclick: move |_| on_undo.call(()),
                "Annuler"
            }
        }
    }
}
