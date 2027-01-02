use crate::{
    components::labels::reminder_access_label, notifications::NotificationAccess,
    state::use_reminder_access,
};
use dioxus::prelude::*;

/// Says whether reminders work on this device, and lets the user turn them on.
#[component]
pub fn ReminderSettings() -> Element {
    let access = use_reminder_access();
    let current = access.current();
    rsx! {
        aside { class: "reminder-settings",
            span { "{reminder_access_label(current)}" }
            if current == NotificationAccess::Undecided {
                button {
                    class: "reminder-enable",
                    r#type: "button",
                    onclick: move |_| async move { access.request().await },
                    "Activer les rappels"
                }
            }
        }
    }
}
