use crate::{
    components::{
        button::{Button, ButtonSize},
        labels::task_title_error_label,
        schedule_labels::schedule_error_label,
    },
    models::{captured_schedule, LocalDate, NewTask, TaskDescription, TaskPriority, TaskTitle},
};
use dioxus::prelude::*;

/// The raw values of the capture form.
#[derive(Clone, Debug, Default, PartialEq)]
struct CaptureDraft {
    title: String,
    date: String,
    time: String,
}

impl CaptureDraft {
    /// Validates the form, filled on `today`.
    ///
    /// Returns the French message of every invalid field.
    fn parse(&self, today: LocalDate) -> Result<NewTask, Vec<String>> {
        let title = TaskTitle::parse(&self.title);
        let schedule = captured_schedule(&self.date, &self.time, today);
        match (title, schedule) {
            (Ok(title), Ok(schedule)) => Ok(NewTask {
                title,
                description: TaskDescription::default(),
                schedule,
                priority: TaskPriority::default(),
            }),
            (title, schedule) => Err([
                title.err().map(|reason| task_title_error_label(&reason)),
                schedule
                    .err()
                    .map(|reason| schedule_error_label(reason).to_owned()),
            ]
            .into_iter()
            .flatten()
            .collect()),
        }
    }
}

/// A floating "+" button that opens a small form to capture a task: a title, and optionally a
/// date and a time (a time alone means `today`).
///
/// Submitting (Enter or the add button) calls `on_add` with the parsed task and closes the form;
/// an invalid value keeps the form open and shows why. Escape closes the form.
#[component]
pub fn QuickCapture(today: LocalDate, on_add: EventHandler<NewTask>) -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(CaptureDraft::default);
    let mut errors = use_signal(Vec::<String>::new);

    let mut close = move || {
        is_open.set(false);
        draft.set(CaptureDraft::default());
        errors.set(Vec::new());
    };

    rsx! {
        if is_open() {
            form {
                class: "quick-capture-form",
                onsubmit: move |event| {
                    event.prevent_default();
                    let parsed = draft.read().parse(today);
                    match parsed {
                        Ok(task) => {
                            on_add.call(task);
                            close();
                        }
                        Err(messages) => errors.set(messages),
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape {
                        close();
                    }
                },
                input {
                    class: "quick-capture-input",
                    r#type: "text",
                    placeholder: "Titre de la tâche",
                    aria_label: "Titre de la tâche",
                    value: "{draft.read().title}",
                    oninput: move |event| draft.write().title = event.value(),
                    onmounted: move |event| async move {
                        let _ = event.set_focus(true).await;
                    },
                }
                Button { r#type: "submit", "Ajouter" }
                div { class: "quick-capture-schedule",
                    label {
                        "Date"
                        input {
                            class: "quick-capture-date",
                            r#type: "date",
                            value: "{draft.read().date}",
                            oninput: move |event| draft.write().date = event.value(),
                        }
                    }
                    label {
                        "Heure"
                        input {
                            class: "quick-capture-time",
                            r#type: "time",
                            value: "{draft.read().time}",
                            oninput: move |event| draft.write().time = event.value(),
                        }
                    }
                }
                for message in errors() {
                    p { class: "quick-capture-error", role: "alert", "{message}" }
                }
            }
        } else {
            Button {
                class: "quick-capture-button",
                size: ButtonSize::Icon,
                aria_label: "Ajouter une tâche",
                onclick: move |_| is_open.set(true),
                "+"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::TaskSchedule;

    fn draft(title: &str, date: &str, time: &str) -> CaptureDraft {
        CaptureDraft {
            title: title.to_owned(),
            date: date.to_owned(),
            time: time.to_owned(),
        }
    }

    fn today() -> LocalDate {
        LocalDate::parse("2027-01-02").expect("date")
    }

    #[test]
    fn a_time_alone_is_today() {
        let task = draft("Appeler", "", "14:00").parse(today()).expect("valid");
        assert_eq!(
            Ok(task.schedule),
            TaskSchedule::parse("at:2027-01-02T14:00")
        );
    }

    #[test]
    fn every_invalid_field_is_reported() {
        assert_eq!(
            draft(" ", "2027-02-30", "").parse(today()),
            Err(vec![
                "Le titre ne peut pas être vide.".to_owned(),
                "Choisis une date valide.".to_owned(),
            ])
        );
    }
}
