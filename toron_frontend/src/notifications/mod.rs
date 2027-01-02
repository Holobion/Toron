//! Showing reminders with the notifications of the browser, while the app is open in it.
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        unused_imports,
        reason = "only the browser build shows notifications"
    )
)]

mod access;
mod reminder_message;
#[cfg(target_arch = "wasm32")]
mod web;

pub use access::NotificationAccess;
pub use reminder_message::ReminderMessage;
#[cfg(target_arch = "wasm32")]
pub use web::{
    claim_for_this_page, current_access, is_page_visible, random_up_to, request_access,
    show_notification,
};

/// Native builds do not show notifications yet.
#[cfg(not(target_arch = "wasm32"))]
pub fn current_access() -> NotificationAccess {
    NotificationAccess::Unavailable
}

/// Native builds do not show notifications yet.
#[cfg(not(target_arch = "wasm32"))]
pub async fn request_access() -> NotificationAccess {
    NotificationAccess::Unavailable
}
