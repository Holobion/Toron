use crate::notifications::{current_access, request_access, NotificationAccess};
use dioxus::prelude::*;

/// Whether reminders can be shown on this device, shared by the settings and the watcher.
#[derive(Clone, Copy)]
pub struct ReminderAccess(Signal<NotificationAccess>);

impl ReminderAccess {
    /// Returns what this browser allows.
    pub fn current(&self) -> NotificationAccess {
        *self.0.read()
    }

    /// Asks the user to allow notifications, in answer to a click.
    pub async fn request(&self) {
        let mut access = self.0;
        access.set(request_access().await);
    }

    /// Reads again what the browser allows, which its own settings can change at any time.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(dead_code, reason = "only the browser build watches the reminders")
    )]
    pub(super) fn refresh(&self) -> NotificationAccess {
        let allowed = current_access();
        let mut access = self.0;
        if *access.peek() != allowed {
            access.set(allowed);
        }
        allowed
    }
}

/// Creates the [`ReminderAccess`] of the calling component and its descendants.
pub fn provide_reminder_access() -> ReminderAccess {
    use_context_provider(|| ReminderAccess(Signal::new(current_access())))
}

/// Returns the [`ReminderAccess`] provided by an ancestor; it must have been created with
/// [`provide_reminder_access`].
pub fn use_reminder_access() -> ReminderAccess {
    use_context::<ReminderAccess>()
}
