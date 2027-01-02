use crate::{
    components::{button::Button, TriageActions, TriageList},
    models::TaskId,
    state::use_task_store,
};
use dioxus::prelude::*;

/// Sorts the new captures; going on records those on screen as sorted.
#[component]
pub fn TriageStep(on_next: EventHandler<()>) -> Element {
    let store = use_task_store();
    let captures = store.new_captures();
    let shown: Vec<TaskId> = captures.iter().map(|task| task.id.clone()).collect();
    let actions = TriageActions {
        on_schedule: use_callback(move |(id, schedule)| store.plan_task(&id, schedule)),
        on_prioritize: use_callback(move |(id, priority)| store.prioritize_task(&id, priority)),
        on_toggle_to_deepen: use_callback(move |id| store.toggle_to_deepen(&id)),
        on_abandon: use_callback(move |id| store.abandon_task(&id)),
    };
    rsx! {
        section { class: "planning-triage",
            h3 { "Tes nouvelles captures" }
            if !captures.is_empty() {
                TriageList { tasks: captures, today: store.today(), actions }
            } else {
                p { class: "planning-empty", "Rien de nouveau à trier." }
            }
            Button {
                class: "planning-next",
                onclick: move |_| {
                    store.finish_triage(&shown);
                    on_next.call(());
                },
                "Continuer"
            }
        }
    }
}
