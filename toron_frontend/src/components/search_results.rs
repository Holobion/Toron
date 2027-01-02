use crate::{
    components::{labels::hidden_results_label, TaskItem, TaskListActions},
    models::{LocalDate, SearchIndex, SearchQuery, TaskMatch},
    state::use_task_store,
};
use dioxus::prelude::*;

/// How many results are shown; beyond that, one more word helps more than a longer list.
const SHOWN_RESULTS: usize = 50;

/// The tasks matching `query`: those still to be done, then the finished and abandoned ones.
#[component]
pub fn SearchResultsView(query: SearchQuery, actions: TaskListActions) -> Element {
    let store = use_task_store();
    let index = use_memo(move || SearchIndex::of(store.tasks(), &store.contributions()));
    let today = store.today();
    let results = index.read().search(&query);
    let count = results.count();
    let hidden_count = count.saturating_sub(SHOWN_RESULTS);
    let shown = results.truncated(SHOWN_RESULTS);
    rsx! {
        section { class: "search-results", aria_label: "Résultats de la recherche",
            if !store.is_loaded() {
                p { role: "status", "Chargement…" }
            } else if count == 0 {
                p { class: "search-empty", role: "status", "Aucune tâche ne correspond." }
            }
            if !shown.open.is_empty() {
                MatchList { class: "search-open", matches: shown.open, today, actions }
            }
            if !shown.closed.is_empty() {
                h3 { class: "day-plan-heading", "Terminées et abandonnées" }
                MatchList { class: "search-closed", matches: shown.closed, today, actions }
            }
            if hidden_count > 0 {
                p { class: "search-more", "{hidden_results_label(hidden_count)}" }
            }
        }
    }
}

/// A list of results, each with the text where the words were found when it is not its title.
#[component]
fn MatchList(
    class: String,
    matches: Vec<TaskMatch>,
    today: LocalDate,
    actions: TaskListActions,
) -> Element {
    rsx! {
        ul { class: "{class}",
            for TaskMatch { task, excerpt } in matches {
                TaskItem {
                    key: "{task.id}",
                    is_top: false,
                    task: task.clone(),
                    today,
                    on_select: {
                        let id = task.id.clone();
                        move |_| actions.on_select.call(id.clone())
                    },
                    on_toggle: {
                        let id = task.id.clone();
                        move |_| actions.on_toggle.call(id.clone())
                    },
                    on_assign: move |_| actions.on_assign_today.call(task.id.clone()),
                    if let Some(excerpt) = excerpt {
                        p { class: "search-excerpt",
                            "{excerpt.before}"
                            mark { "{excerpt.found}" }
                            "{excerpt.after}"
                        }
                    }
                }
            }
        }
    }
}
