use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::undated_tasks_label,
        TaskList, TaskListActions,
    },
    models::{DayPlan, LocalDate},
};
use dioxus::prelude::*;

/// Renders the `plan` of the day `today`: its tasks, those of the coming days when there are any,
/// and a discreet count of the tasks without a date, which calls `on_show_undated`.
#[component]
pub fn TodayView(
    plan: DayPlan,
    today: LocalDate,
    actions: TaskListActions,
    on_show_undated: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "today-tasks",
            h3 { class: "day-plan-heading", "Aujourd'hui" }
            TaskList {
                tasks: plan.today,
                top_task: plan.top_task,
                today,
                empty_message: "Rien de prévu aujourd'hui.",
                actions,
            }
        }
        if !plan.upcoming.is_empty() {
            section { class: "upcoming-tasks",
                h3 { class: "day-plan-heading", "7 prochains jours" }
                TaskList {
                    tasks: plan.upcoming,
                    today,
                    empty_message: "",
                    actions,
                }
            }
        }
        if plan.undated_count > 0 {
            Button {
                class: "undated-tasks",
                variant: ButtonVariant::Ghost,
                onclick: move |_| on_show_undated.call(()),
                "{undated_tasks_label(plan.undated_count)}"
            }
        }
    }
}
