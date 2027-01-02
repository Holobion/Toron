use super::{
    leftovers_step::LeftoversStep, pick_step::PickStep, ritual_summary::RitualSummary,
    top_task_step::TopTaskStep, triage_step::TriageStep,
};
use crate::{
    components::{schedule_labels::day_label, RitualProgress, UndoBar},
    models::{LocalDate, RitualBacklog, RitualStep},
    state::{use_task_store, TaskStore},
};
use dioxus::prelude::*;

/// What the page shows for a day.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Deciding(RitualStep),
    Completed,
}

fn backlog(store: TaskStore, day: LocalDate) -> RitualBacklog {
    RitualBacklog {
        has_captures: !store.new_captures().is_empty(),
        has_leftovers: !store.leftovers(day).is_empty(),
    }
}

/// Returns where the planning of `day` stands: what was decided is stored, so a planning left
/// midway, here or on another device, resumes at the first step with something to decide.
fn resumed_stage(store: TaskStore, day: LocalDate) -> Stage {
    if store
        .daily_plan(day)
        .is_some_and(|plan| plan.is_completed())
    {
        Stage::Completed
    } else {
        Stage::Deciding(RitualStep::first(backlog(store, day)))
    }
}

/// The steps that plan `day`, then a summary, which may call `on_plan_day` to go on with another
/// day. Until the user does something here, the step shown follows what the synchronization brings.
#[component]
pub fn DayRitual(day: LocalDate, on_plan_day: EventHandler<LocalDate>) -> Element {
    let store = use_task_store();
    let mut chosen = use_signal(|| None::<(LocalDate, Stage)>);
    let chosen_stage = move || {
        let chosen = *chosen.read();
        chosen.and_then(|(chosen_day, stage)| (chosen_day == day).then_some(stage))
    };
    let stage = chosen_stage().unwrap_or_else(|| resumed_stage(store, day));
    let mut go_to = move |next: Stage| {
        store.forget_undo();
        chosen.set(Some((day, next)));
    };
    let mut go_to_step_after = move |step: RitualStep| {
        let next = step
            .next(backlog(store, day))
            .map_or(Stage::Completed, Stage::Deciding);
        go_to(next);
    };

    rsx! {
        div {
            class: "day-ritual",
            onclick: move |_| {
                if chosen_stage().is_none() {
                    chosen.set(Some((day, stage)));
                }
            },
            match stage {
                Stage::Completed => rsx! {
                    RitualSummary {
                        day,
                        on_review: move |_| {
                            go_to(Stage::Deciding(RitualStep::first(backlog(store, day))));
                        },
                        on_plan_day,
                    }
                },
                Stage::Deciding(step) => rsx! {
                    h2 { "Planifier {day_label(day, store.today())}" }
                    RitualProgress { current: step, on_select: move |step| go_to(Stage::Deciding(step)) }
                    match step {
                        RitualStep::Triage => rsx! {
                            TriageStep { day, on_next: move |_| go_to_step_after(step) }
                        },
                        RitualStep::Leftovers => rsx! {
                            LeftoversStep { day, on_next: move |_| go_to_step_after(step) }
                        },
                        RitualStep::Pick => rsx! {
                            PickStep { day, on_next: move |_| go_to_step_after(step) }
                        },
                        RitualStep::TopTask => rsx! {
                            TopTaskStep { day, on_next: move |_| go_to_step_after(step) }
                        },
                    }
                },
            }
            if let Some(undo) = store.undoable() {
                UndoBar { undo, on_undo: move |_| store.undo() }
            }
        }
    }
}
