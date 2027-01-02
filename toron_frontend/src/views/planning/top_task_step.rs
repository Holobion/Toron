use crate::{
    components::{button::Button, TopTaskChoice},
    models::{DayAgenda, LocalDate},
    state::use_task_store,
};
use dioxus::prelude::*;

/// Chooses the most important task of `day`, then finishes its planning. The choice is stored at
/// once; without one, the planned task with the highest priority is proposed.
#[component]
pub fn TopTaskStep(day: LocalDate, on_next: EventHandler<()>) -> Element {
    let store = use_task_store();
    let agenda = DayAgenda::of(store.tasks(), day);
    let chosen = store.daily_plan(day).and_then(|plan| plan.top_task_id);
    let top_task = agenda.top_task(chosen.as_ref()).map(|task| task.id.clone());
    rsx! {
        section { class: "planning-top-task",
            h3 { "Laquelle compte le plus ?" }
            if let Some(selected) = top_task.clone() {
                TopTaskChoice {
                    tasks: agenda.planned,
                    selected,
                    today: store.today(),
                    on_choose: move |id| store.choose_top_task(day, &id),
                }
            } else {
                p { class: "planning-empty", "Rien de prévu : profites-en, ou ajoute une tâche à l'étape précédente." }
            }
            Button {
                class: "planning-next",
                onclick: move |_| {
                    store.complete_planning(day, top_task.clone());
                    on_next.call(());
                },
                "Terminer"
            }
        }
    }
}
