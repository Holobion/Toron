use crate::{
    components::{
        button::{Button, ButtonVariant},
        labels::{task_description_error_label, task_title_error_label},
    },
    models::{Task, TaskDescription, TaskTitle},
};
use dioxus::prelude::*;

/// A form pre-filled with the title and description of `task`.
///
/// Saving calls `on_save` with the parsed values; an invalid value keeps the form open and shows
/// why. Cancelling calls `on_cancel`.
#[component]
pub fn TaskEditForm(
    task: Task,
    on_save: EventHandler<(TaskTitle, TaskDescription)>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut title = use_signal(|| task.title.as_str().to_owned());
    let mut description = use_signal(|| task.description.as_str().to_owned());
    let mut errors = use_signal(Vec::<String>::new);

    rsx! {
        form {
            class: "task-edit-form",
            onsubmit: move |event| {
                event.prevent_default();
                match (TaskTitle::parse(&title()), TaskDescription::parse(&description())) {
                    (Ok(parsed_title), Ok(parsed_description)) => {
                        on_save.call((parsed_title, parsed_description));
                    }
                    (parsed_title, parsed_description) => {
                        let mut messages = Vec::new();
                        if let Err(reason) = parsed_title {
                            messages.push(task_title_error_label(&reason));
                        }
                        if let Err(reason) = parsed_description {
                            messages.push(task_description_error_label(&reason));
                        }
                        errors.set(messages);
                    }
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
