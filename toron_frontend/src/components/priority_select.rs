use crate::{components::labels::task_priority_description, models::TaskPriority};
use dioxus::prelude::*;

/// A list of every priority, with `priority` selected; a choice calls `on_select`.
#[component]
pub fn PrioritySelect(priority: TaskPriority, on_select: EventHandler<TaskPriority>) -> Element {
    rsx! {
        label {
            "Priorité"
            select {
                class: "priority-select",
                onchange: move |event| {
                    if let Some(choice) = TaskPriority::from_name(&event.value()) {
                        on_select.call(choice);
                    }
                },
                for option in TaskPriority::ALL {
                    option {
                        key: "{option.as_str()}",
                        value: option.as_str(),
                        selected: option == priority,
                        "{task_priority_description(option)}"
                    }
                }
            }
        }
    }
}
