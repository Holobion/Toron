use crate::components::button::{Button, ButtonVariant};
use dioxus::prelude::*;

/// The field where the user types what to search for. Every change of its `text` calls
/// `on_change`; the clear button and Escape empty it.
#[component]
pub fn SearchField(text: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        div { class: "search-field", role: "search",
            input {
                class: "search-input",
                r#type: "text",
                inputmode: "search",
                autocomplete: "off",
                aria_label: "Rechercher dans les tâches",
                placeholder: "Rechercher…",
                value: "{text}",
                oninput: move |event| on_change.call(event.value()),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape {
                        on_change.call(String::new());
                    }
                },
            }
            if !text.is_empty() {
                Button {
                    class: "search-clear",
                    variant: ButtonVariant::Ghost,
                    aria_label: "Effacer la recherche",
                    onclick: move |_| on_change.call(String::new()),
                    "Effacer"
                }
            }
        }
    }
}
