use crate::{
    components::{
        button::{Button, ButtonSize},
        labels::task_title_error_label,
    },
    models::{TaskTitle, TaskTitleError},
};
use dioxus::prelude::*;

/// A floating "+" button that opens a one-field form to capture a task.
///
/// Submitting (Enter or the add button) calls `on_add` with the parsed title and closes the form;
/// an invalid title keeps the form open and shows why. Escape closes the form.
#[component]
pub fn QuickCapture(on_add: EventHandler<TaskTitle>) -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<TaskTitleError>);

    let mut close = move || {
        is_open.set(false);
        draft.set(String::new());
        error.set(None);
    };

    rsx! {
        if is_open() {
            form {
                class: "quick-capture-form",
                onsubmit: move |event| {
                    event.prevent_default();
                    match TaskTitle::parse(&draft()) {
                        Ok(title) => {
                            on_add.call(title);
                            close();
                        }
                        Err(reason) => error.set(Some(reason)),
                    }
                },
                input {
                    class: "quick-capture-input",
                    r#type: "text",
                    placeholder: "Titre de la tâche",
                    aria_label: "Titre de la tâche",
                    value: "{draft}",
                    oninput: move |event| draft.set(event.value()),
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Escape {
                            close();
                        }
                    },
                    onmounted: move |event| async move {
                        let _ = event.set_focus(true).await;
                    },
                }
                Button { r#type: "submit", "Ajouter" }
                if let Some(reason) = error() {
                    p { class: "quick-capture-error", role: "alert", "{task_title_error_label(&reason)}" }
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
