use crate::{
    components::{button::Button, labels::contribution_content_error_label},
    models::{Contribution, ContributionContent, ContributionContentError},
};
use dioxus::prelude::*;

/// The activity log of a task: its `entries` (oldest first, each with its creation time) and a form to add one.
///
/// Submitting calls `on_add` with the parsed text and clears the field; an invalid text keeps it and shows why.
#[component]
pub fn ActivityLog(
    entries: Vec<Contribution>,
    on_add: EventHandler<ContributionContent>,
) -> Element {
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<ContributionContentError>);

    rsx! {
        section { class: "activity-log",
            h3 { "Activité" }
            if entries.is_empty() {
                p { class: "activity-empty", "Aucune entrée pour le moment." }
            } else {
                ul { class: "activity-entries",
                    for entry in entries {
                        li { key: "{entry.id}", class: "activity-entry",
                            time { class: "activity-time", "{entry.created_at.format_utc()} UTC" }
                            p { class: "activity-content", "{entry.content.as_str()}" }
                        }
                    }
                }
            }
            form {
                class: "activity-form",
                onsubmit: move |event| {
                    event.prevent_default();
                    match ContributionContent::parse(&draft()) {
                        Ok(content) => {
                            on_add.call(content);
                            draft.set(String::new());
                            error.set(None);
                        }
                        Err(reason) => error.set(Some(reason)),
                    }
                },
                textarea {
                    class: "activity-input",
                    rows: "2",
                    placeholder: "Ajouter une entrée (avancement, note…)",
                    aria_label: "Nouvelle entrée",
                    value: "{draft}",
                    oninput: move |event| draft.set(event.value()),
                }
                Button { r#type: "submit", class: "activity-add", "Ajouter l'entrée" }
                if let Some(reason) = error() {
                    p { class: "activity-error", role: "alert", "{contribution_content_error_label(&reason)}" }
                }
            }
        }
    }
}
