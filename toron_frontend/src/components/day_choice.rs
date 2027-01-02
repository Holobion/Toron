use crate::{
    components::{
        button::{Button, ButtonVariant},
        SchedulePicker,
    },
    models::{LocalDate, TaskSchedule},
};
use dioxus::prelude::*;

/// Buttons to choose when to do a task scheduled `schedule`, as read on `today`: today and
/// tomorrow in one press (the time of the task is kept), or any other schedule in a small form.
/// The day already chosen is highlighted. A choice calls `on_choose`.
#[component]
pub fn DayChoice(
    schedule: TaskSchedule,
    today: LocalDate,
    on_choose: EventHandler<TaskSchedule>,
) -> Element {
    let mut is_picking = use_signal(|| false);
    let tomorrow = today.plus_days(1).unwrap_or(today);
    rsx! {
        div { class: "day-choice", role: "group", aria_label: "Quand",
            for (day , name , label) in [(today, "today", "Aujourd'hui"), (tomorrow, "tomorrow", "Demain")] {
                Button {
                    key: "{name}",
                    class: "day-choice-button",
                    "data-day": name,
                    variant: if schedule.first_day() == Some(day) { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    aria_pressed: schedule.first_day() == Some(day),
                    onclick: move |_| {
                        is_picking.set(false);
                        on_choose.call(schedule.moved_to(day));
                    },
                    "{label}"
                }
            }
            Button {
                class: "day-choice-button",
                "data-day": "other",
                variant: ButtonVariant::Outline,
                aria_expanded: is_picking(),
                onclick: move |_| is_picking.toggle(),
                "Autre…"
            }
        }
        if is_picking() {
            SchedulePicker {
                schedule,
                on_pick: move |schedule| {
                    is_picking.set(false);
                    on_choose.call(schedule);
                },
                on_cancel: move |_| is_picking.set(false),
            }
        }
    }
}
