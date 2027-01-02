use crate::{
    components::{button::Button, TriageActions, TriageList},
    models::LocalDate,
    state::use_task_store,
};
use dioxus::prelude::*;

/// Sorts the tasks captured since the last ritual; going on records them as sorted.
#[component]
pub fn TriageStep(day: LocalDate, on_next: EventHandler<()>) -> Element {
    let store = use_task_store();
    let captures = store.new_captures();
    let has_captures = !captures.is_empty();
    let actions = TriageActions {
        on_schedule: use_callback(move |(id, schedule)| store.plan_task(&id, schedule)),
        on_prioritize: use_callback(move |(id, priority)| store.prioritize_task(&id, priority)),
        on_abandon: use_callback(move |id| store.abandon_task(&id)),
    };
    rsx! {
        section { class: "planning-triage",
            h3 { "Tes nouvelles captures" }
            if has_captures {
                TriageList { tasks: captures, today: store.today(), actions }
            } else {
                p { class: "planning-empty", "Rien de nouveau à trier." }
            }
            Button {
                class: "planning-next",
                onclick: move |_| {
                    if has_captures {
                        store.finish_triage(day);
                    }
                    on_next.call(());
                },
                "Continuer"
            }
        }
    }
}
