use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::{task_description_error_label, task_title_error_label},
        schedule_labels::schedule_error_label,
        PrioritySelect, ScheduleEditor,
    },
    models::{ScheduleDraft, Task, TaskDescription, TaskEdit, TaskPriority, TaskTitle},
};
use dioxus::prelude::*;

/// Validates the raw values of the form.
///
/// Returns the French message of every invalid value.
fn parse_edit(
    title: &str,
    description: &str,
    schedule: &ScheduleDraft,
    priority: TaskPriority,
) -> Result<TaskEdit, Vec<String>> {
    match (
        TaskTitle::parse(title),
        TaskDescription::parse(description),
        schedule.parse(),
    ) {
        (Ok(title), Ok(description), Ok(schedule)) => Ok(TaskEdit {
            title,
            description,
            schedule,
            priority,
        }),
        (title, description, schedule) => Err([
            title.err().map(|reason| task_title_error_label(&reason)),
            description
                .err()
                .map(|reason| task_description_error_label(&reason)),
            schedule
                .err()
                .map(|reason| schedule_error_label(reason).to_owned()),
        ]
        .into_iter()
        .flatten()
        .collect()),
    }
}

/// A form pre-filled with the title, description, schedule and priority of `task`.
///
/// Saving calls `on_save` with the parsed values; an invalid value keeps the form open and shows
/// why. Cancelling calls `on_cancel`.
#[component]
pub fn TaskEditForm(
    task: Task,
    on_save: EventHandler<TaskEdit>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut title = use_signal(|| task.title.as_str().to_owned());
    let mut description = use_signal(|| task.description.as_str().to_owned());
    let schedule = use_signal(|| ScheduleDraft::from(task.schedule));
    let mut priority = use_signal(|| task.priority);
    let mut errors = use_signal(Vec::<String>::new);

    rsx! {
        form {
            class: "task-edit-form",
            onsubmit: move |event| {
                event.prevent_default();
                let parsed = parse_edit(&title.read(), &description.read(), &schedule.read(), priority());
                match parsed {
                    Ok(edit) => on_save.call(edit),
                    Err(messages) => errors.set(messages),
                }
            },
            label {
                "Titre"
                input {
                    class: "task-edit-title",
                    r#type: "text",
                    value: "{title}",
                    oninput: move |event| title.set(event.value()),
                }
            }
            label {
                "Description"
                textarea {
                    class: "task-edit-description",
                    rows: "4",
                    value: "{description}",
                    oninput: move |event| description.set(event.value()),
                }
            }
            ScheduleEditor { draft: schedule }
            PrioritySelect { priority: priority(), on_select: move |choice| priority.set(choice) }
            for message in errors() {
                p { class: "task-edit-error", role: "alert", "{message}" }
            }
            div { class: "task-edit-actions",
                Button { r#type: "submit", class: "task-edit-save", "Enregistrer" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_cancel.call(()),
                    "Annuler"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ScheduleKind, TaskSchedule};

    #[test]
    fn reports_every_invalid_value() {
        let schedule = ScheduleDraft {
            kind: ScheduleKind::Deadline,
            ..ScheduleDraft::default()
        };
        assert_eq!(
            parse_edit("", "", &schedule, TaskPriority::P3),
            Err(vec![
                "Le titre ne peut pas être vide.".to_owned(),
                "Choisis une date valide.".to_owned(),
            ])
        );
    }

    #[test]
    fn builds_the_edit_from_valid_values() {
        let edit =
            parse_edit(" Lire ", "", &ScheduleDraft::default(), TaskPriority::P2).expect("valid");
        assert_eq!(edit.title.as_str(), "Lire");
        assert_eq!(edit.schedule, TaskSchedule::Whenever);
        assert_eq!(edit.priority, TaskPriority::P2);
    }
}
