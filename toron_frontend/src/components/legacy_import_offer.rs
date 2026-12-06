use crate::{
    components::button::{Button, ButtonVariant},
    services::{answer_offer, find_legacy_data, LegacyData},
    state::{use_session_store, use_task_store},
    storage::default_storage,
};
use dioxus::prelude::*;

/// A banner offering to import the tasks and entries that earlier versions saved in this
/// browser, shown once per user until they import them or decline.
#[component]
pub fn LegacyImportOffer() -> Element {
    let sessions = use_session_store();
    let store = use_task_store();
    let offer = use_signal(|| {
        let user = sessions.current()?.user_id;
        find_legacy_data(&default_storage(), &user).ok().flatten()
    });

    let Some(data) = offer() else {
        return rsx! {};
    };
    let answer = move |imported: bool| {
        if let Some(session) = sessions.current() {
            // Failing to record the answer only means the offer is made again next time.
            let _ = answer_offer(&default_storage(), &session.user_id, imported);
        }
        let mut offer = offer;
        offer.set(None);
    };

    rsx! {
        section { class: "legacy-import", role: "status",
            p { "{offer_label(&data)}" }
            Button {
                class: "legacy-import-accept",
                onclick: {
                    let data = data.clone();
                    move |_| {
                        store.import_legacy(&data);
                        answer(true);
                    }
                },
                "Importer"
            }
            Button {
                class: "legacy-import-decline",
                variant: ButtonVariant::Outline,
                onclick: move |_| answer(false),
                "Ignorer"
            }
        }
    }
}

/// Describes what can be imported, in French.
fn offer_label(data: &LegacyData) -> String {
    let tasks = match data.tasks.len() {
        0 => String::new(),
        1 => "1 tâche".to_owned(),
        count => format!("{count} tâches"),
    };
    let entries = match data.contributions.len() {
        0 => String::new(),
        1 => "1 entrée".to_owned(),
        count => format!("{count} entrées"),
    };
    let found = [tasks, entries]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" et ");
    format!("Des données enregistrées sur cet appareil avant la synchronisation ({found}) peuvent être importées dans votre compte.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_can_be_imported() {
        assert_eq!(
            offer_label(&LegacyData::default()),
            "Des données enregistrées sur cet appareil avant la synchronisation () peuvent être importées dans votre compte."
        );
    }
}
