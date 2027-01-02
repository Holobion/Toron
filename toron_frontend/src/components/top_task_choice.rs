use crate::{
    components::PlanningTask,
    models::{LocalDate, Task, TaskId},
};
use dioxus::prelude::*;

/// Chooses one of the planned `tasks`, as read on `today`, as the most important one. Another
/// choice than `selected` calls `on_choose`.
#[component]
pub fn TopTaskChoice(
    tasks: Vec<Task>,
    selected: TaskId,
    today: LocalDate,
    on_choose: EventHandler<TaskId>,
) -> Element {
    rsx! {
        div { class: "top-task-choice", role: "radiogroup", aria_label: "La plus importante",
            for task in tasks {
                label { key: "{task.id}", class: "top-task-option",
                    input {
                        r#type: "radio",
                        name: "top-task",
                        checked: task.id == selected,
                        onchange: {
                            let id = task.id.clone();
                            move |_| on_choose.call(id.clone())
                        },
                    }
                    PlanningTask { task: task.clone(), today }
                }
            }
        }
    }
}
