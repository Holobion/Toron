use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::planned_tasks_label,
        schedule_labels::day_label,
    },
    models::{DayAgenda, HomeView, LocalDate},
    state::use_task_store,
    Route,
};
use dioxus::prelude::*;

/// Says that `day` is planned. `on_review` goes through its steps again; once today is planned,
/// the next day can be too, which calls `on_plan_day`.
#[component]
pub fn RitualSummary(
    day: LocalDate,
    on_review: EventHandler<()>,
    on_plan_day: EventHandler<LocalDate>,
) -> Element {
    let store = use_task_store();
    let navigator = use_navigator();
    let today = store.today();
    let agenda = DayAgenda::of(store.tasks(), day);
    let chosen = store.daily_plan(day).and_then(|plan| plan.top_task_id);
    let top_task = agenda
        .planned
        .iter()
        .find(|task| Some(&task.id) == chosen.as_ref());
    let tomorrow = today.plus_days(1).filter(|_| day == today);
    rsx! {
        h2 { "C'est prêt pour {day_label(day, today)}" }
        section { class: "planning-summary",
            p { "{planned_tasks_label(agenda.planned.len())}" }
            if let Some(task) = top_task {
                p { class: "planning-summary-top",
                    "La plus importante : "
                    strong { "{task.title.as_str()}" }
                }
            }
            div { class: "planning-summary-actions",
                Button {
                    class: "planning-home",
                    onclick: move |_| {
                        store.set_home_view(HomeView::Today);
                        navigator.push(Route::Home {});
                    },
                    "Voir mes tâches"
                }
                Button {
                    class: "planning-review",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_review.call(()),
                    "Revoir le plan"
                }
                if let Some(tomorrow) = tomorrow {
                    Button {
                        class: "planning-tomorrow",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| on_plan_day.call(tomorrow),
                        "Planifier demain"
                    }
                }
            }
        }
    }
}
