use crate::{
    components::{
        button::{Button, ButtonVariant},
        schedule_labels::schedule_error_label,
        ScheduleEditor,
    },
    models::{ScheduleDraft, TaskSchedule},
};
use dioxus::prelude::*;

/// A small form to choose any schedule, filled with `schedule`. A valid choice calls `on_pick`;
/// an invalid one shows why. Cancelling calls `on_cancel`.
#[component]
pub fn SchedulePicker(
    schedule: TaskSchedule,
    on_pick: EventHandler<TaskSchedule>,
    on_cancel: EventHandler<()>,
) -> Element {
    let draft = use_signal(|| ScheduleDraft::from(schedule));
    let mut error = use_signal(|| None::<&'static str>);
    rsx! {
        form {
            class: "schedule-picker",
            onsubmit: move |event| {
                event.prevent_default();
                let parsed = draft.read().parse();
                match parsed {
                    Ok(schedule) => on_pick.call(schedule),
                    Err(reason) => error.set(Some(schedule_error_label(reason))),
                }
            },
            ScheduleEditor { draft }
            if let Some(message) = error() {
                p { class: "schedule-picker-error", role: "alert", "{message}" }
            }
            Button { r#type: "submit", class: "schedule-picker-save", "Valider" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                onclick: move |_| on_cancel.call(()),
                "Annuler"
            }
        }
    }
}
