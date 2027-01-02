use crate::{
    components::{button::Button, schedule_labels::day_label, PlannedList, SuggestionList},
    models::{DayAgenda, LocalDate},
    state::use_task_store,
};
use dioxus::prelude::*;

/// Shows what is planned for `day` and suggests other tasks to add to it, those to deepen apart.
#[component]
pub fn PickStep(day: LocalDate, on_next: EventHandler<()>) -> Element {
    let store = use_task_store();
    let today = store.today();
    let agenda = DayAgenda::of(store.tasks(), day);
    rsx! {
        section { class: "planning-pick",
            h3 { "Déjà prévu {day_label(day, today)}" }
            if agenda.planned.is_empty() {
                p { class: "planning-empty", "Rien pour l'instant." }
            } else {
                PlannedList { tasks: agenda.planned, today }
            }
            if !agenda.suggestions.is_empty() {
                h3 { "À ajouter ?" }
                SuggestionList {
                    tasks: agenda.suggestions,
                    today,
                    on_pick: move |id| store.pick_task(&id, day),
                }
            }
            if !agenda.to_deepen.is_empty() {
                section { class: "planning-to-deepen",
                    h3 { "À approfondir ?" }
                    SuggestionList {
                        tasks: agenda.to_deepen,
                        today,
                        on_pick: move |id| store.pick_task(&id, day),
                    }
                }
            }
            Button {
                class: "planning-next",
                onclick: move |_| on_next.call(()),
                "Continuer"
            }
        }
    }
}
