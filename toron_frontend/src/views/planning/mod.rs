//! The daily planning ritual, at `/planification`.

mod day_ritual;
mod leftovers_step;
mod pick_step;
mod ritual_summary;
mod top_task_step;
mod triage_step;

use crate::{components::labels::store_error_label, models::LocalDate, state::use_task_store};
use day_ritual::DayRitual;
use dioxus::prelude::*;

/// The page where a day is planned in a few guided steps.
#[component]
pub fn Planning() -> Element {
    let store = use_task_store();
    use_hook(move || store.forget_undo());
    use_drop(move || store.forget_undo());
    rsx! {
        section { id: "planning",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{store_error_label(&error)}" }
            }
            if store.is_loaded() {
                PlanningSession {}
            } else {
                p { role: "status", "Chargement…" }
            }
        }
    }
}

/// Plans one day, chosen when the page opens: it does not change under the user when the evening
/// starts, unless that day is over.
#[component]
fn PlanningSession() -> Element {
    let store = use_task_store();
    let mut chosen_day = use_signal(|| store.day_to_plan());
    let today = store.today();
    use_effect(move || {
        if *chosen_day.read() < store.today() {
            chosen_day.set(store.day_to_plan());
        }
    });
    let day = chosen_day().max(today);
    rsx! {
        DayRitual {
            day,
            on_plan_day: move |day: LocalDate| {
                store.forget_undo();
                chosen_day.set(day);
            },
        }
    }
}
