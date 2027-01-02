use crate::{
    components::schedule_labels::schedule_kind_label,
    models::{ScheduleDraft, ScheduleKind},
};
use dioxus::prelude::*;

/// The schedule part of a form: a choice of kind, then the date and time fields of that kind.
/// Every change is written to `draft`.
#[component]
pub fn ScheduleEditor(draft: Signal<ScheduleDraft>) -> Element {
    let kind = draft.read().kind;
    rsx! {
        label {
            "Quand"
            select {
                class: "schedule-kind",
                onchange: move |event| {
                    if let Some(kind) = ScheduleKind::from_name(&event.value()) {
                        draft.write().kind = kind;
                    }
                },
                for option in ScheduleKind::ALL {
                    option {
                        key: "{option.as_str()}",
                        value: option.as_str(),
                        selected: option == kind,
                        "{schedule_kind_label(option)}"
                    }
                }
            }
        }
        match kind {
            ScheduleKind::Whenever => rsx! {},
            ScheduleKind::Deadline => rsx! {
                label {
                    "À faire pour le"
                    input {
                        class: "schedule-date",
                        r#type: "date",
                        value: "{draft.read().date}",
                        oninput: move |event| draft.write().date = event.value(),
                    }
                }
            },
            ScheduleKind::At => rsx! {
                label {
                    "Le"
                    input {
                        class: "schedule-moment",
                        r#type: "datetime-local",
                        value: "{draft.read().moment}",
                        oninput: move |event| draft.write().moment = event.value(),
                    }
                }
            },
            ScheduleKind::Window => rsx! {
                label {
                    "Début"
                    input {
                        class: "schedule-start",
                        r#type: "datetime-local",
                        value: "{draft.read().start}",
                        oninput: move |event| draft.write().start = event.value(),
                    }
                }
                label {
                    "Fin"
                    input {
                        class: "schedule-end",
                        r#type: "datetime-local",
                        value: "{draft.read().end}",
                        oninput: move |event| draft.write().end = event.value(),
                    }
                }
            },
        }
    }
}
