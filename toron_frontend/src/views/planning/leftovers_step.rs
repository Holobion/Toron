use crate::{
    components::{
        button::{Button, ButtonVariant},
        schedule_labels::day_label,
        LeftoverActions, LeftoverList,
    },
    models::{postponed_day, LocalDate, TaskId},
    state::use_task_store,
};
use dioxus::prelude::*;

/// Decides on the unfinished tasks of the days before `day`.
#[component]
pub fn LeftoversStep(day: LocalDate, on_next: EventHandler<()>) -> Element {
    let store = use_task_store();
    let today = store.today();
    let leftovers = store.leftovers(day);
    let ids: Vec<TaskId> = leftovers.iter().map(|task| task.id.clone()).collect();
    let actions = LeftoverActions {
        on_finish: use_callback(move |id| store.finish_task(&id)),
        on_keep: use_callback(move |id| store.keep_tasks(&[id], day)),
        on_postpone: use_callback(move |id| store.postpone_task(&id, postponed_day(day))),
        on_abandon: use_callback(move |id| store.abandon_task(&id)),
    };
    rsx! {
        section { class: "planning-leftovers",
            h3 { "Ce qui n'est pas terminé" }
            if leftovers.is_empty() {
                p { class: "planning-empty", "Tout est décidé." }
            } else {
                if leftovers.len() > 1 {
                    Button {
                        class: "leftover-keep-all",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| store.keep_tasks(&ids, day),
                        "Tout garder pour {day_label(day, today)}"
                    }
                }
                LeftoverList { tasks: leftovers, today, day, actions }
            }
            Button {
                class: "planning-next",
                onclick: move |_| on_next.call(()),
                "Continuer"
            }
        }
    }
}
