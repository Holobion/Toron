use crate::{
    components::button::{Button, ButtonVariant},
    models::Task,
};
use dioxus::prelude::*;

/// A switch that is on while `task` is to deepen; pressing it calls `on_toggle`.
#[component]
pub fn ToDeepenButton(task: Task, on_toggle: EventHandler<()>) -> Element {
    let is_marked = task.is_to_deepen();
    rsx! {
        Button {
            class: "to-deepen-toggle",
            variant: if is_marked { ButtonVariant::Primary } else { ButtonVariant::Outline },
            aria_pressed: is_marked,
            aria_label: "À approfondir : {task.title.as_str()}",
            onclick: move |_| on_toggle.call(()),
            "À approfondir"
        }
    }
}
