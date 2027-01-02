use crate::{
    components::{
        button::Button, labels::store_error_label, schedule_labels::day_label, TriageActions,
        TriageList, UndoBar,
    },
    state::use_task_store,
};
use dioxus::prelude::*;

/// The page where the next day is planned, at `/planification`.
#[component]
pub fn Planning() -> Element {
    let store = use_task_store();
    let today = store.today();
    let day = store.day_to_plan();
    let captures = store.new_captures();
    use_drop(move || store.forget_undo());
    let triage_actions = TriageActions {
        on_schedule: use_callback(move |(id, schedule)| store.plan_task(&id, schedule)),
        on_prioritize: use_callback(move |(id, priority)| store.prioritize_task(&id, priority)),
        on_abandon: use_callback(move |id| store.abandon_task(&id)),
    };

    rsx! {
        section { id: "planning",
            if let Some(error) = store.last_error() {
                p { role: "alert", class: "error", "{store_error_label(&error)}" }
            }
            h2 { "Planifier {day_label(day, today)}" }
            if !store.is_loaded() {
                p { role: "status", "Chargement…" }
            } else {
                section { class: "planning-triage",
                    h3 { "Nouvelles captures" }
                    if captures.is_empty() {
                        p { class: "planning-empty", "Rien de nouveau à trier." }
                    } else {
                        TriageList { tasks: captures, today, actions: triage_actions }
                        Button {
                            class: "triage-finish",
                            onclick: move |_| store.finish_triage(day),
                            "Tri terminé"
                        }
                    }
                }
            }
            if let Some(undo) = store.undoable() {
                UndoBar { undo, on_undo: move |_| store.undo() }
            }
        }
    }
}
