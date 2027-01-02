use crate::{components::labels::task_priority_description, models::TaskPriority};
use dioxus::prelude::*;

/// The priority field of a form: a list of every priority. A choice is written to `priority`.
#[component]
pub fn PrioritySelect(priority: Signal<TaskPriority>) -> Element {
    rsx! {
        label {
            "Priorité"
            select {
                class: "priority-select",
                onchange: move |event| {
                    if let Some(choice) = TaskPriority::from_name(&event.value()) {
                        priority.set(choice);
                    }
                },
                for option in TaskPriority::ALL {
                    option {
                        key: "{option.as_str()}",
                        value: option.as_str(),
                        selected: option == priority(),
                        "{task_priority_description(option)}"
                    }
                }
            }
        }
    }
}
