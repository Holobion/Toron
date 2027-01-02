use crate::{components::labels::ritual_step_label, models::RitualStep};
use dioxus::prelude::*;

/// The steps of the ritual with the `current` one highlighted. Any step can be opened, which calls
/// `on_select`.
#[component]
pub fn RitualProgress(current: RitualStep, on_select: EventHandler<RitualStep>) -> Element {
    rsx! {
        ol { class: "ritual-progress", aria_label: "Étapes",
            for (index , step) in RitualStep::ALL.into_iter().enumerate() {
                li { key: "{index}",
                    button {
                        r#type: "button",
                        class: "ritual-step",
                        aria_current: if step == current { "step" },
                        onclick: move |_| on_select.call(step),
                        "{index + 1}. {ritual_step_label(step)}"
                    }
                }
            }
        }
    }
}
