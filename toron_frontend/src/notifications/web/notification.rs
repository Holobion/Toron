use crate::notifications::{NotificationAccess, ReminderMessage};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Notification, NotificationOptions, NotificationPermission};

/// Returns whether this browser lets the app show notifications, without asking the user.
pub fn current_access() -> NotificationAccess {
    if !can_show_notifications() {
        return NotificationAccess::Unavailable;
    }
    match Notification::permission() {
        NotificationPermission::Granted => NotificationAccess::Granted,
        NotificationPermission::Denied => NotificationAccess::Denied,
        _ => NotificationAccess::Undecided,
    }
}

/// Asks the user to allow notifications, and returns what is allowed afterwards. Browsers want it
/// to be called in answer to a click.
pub async fn request_access() -> NotificationAccess {
    if can_show_notifications() {
        if let Ok(answer) = Notification::request_permission() {
            let _ = JsFuture::from(answer).await;
        }
    }
    current_access()
}

/// Shows `message`; a click on it brings the page to the front and calls `on_click`. Returns
/// whether the browser accepted it.
pub fn show_notification(message: &ReminderMessage, on_click: impl FnOnce() + 'static) -> bool {
    let options = NotificationOptions::new();
    options.set_body(&message.body);
    options.set_tag(&message.tag);
    let Ok(notification) = Notification::new_with_options(&message.title, &options) else {
        return false;
    };
    let shown = notification.clone();
    let clicked = Closure::once_into_js(move || {
        if let Some(window) = web_sys::window() {
            let _ = window.focus();
        }
        shown.close();
        on_click();
    });
    notification.set_onclick(Some(clicked.unchecked_ref()));
    true
}

/// Notifications need HTTPS (or `localhost`). Browsers on Android have the API but refuse to show
/// one from a page.
fn can_show_notifications() -> bool {
    web_sys::window().is_some_and(|window| {
        let is_on_android = window
            .navigator()
            .user_agent()
            .is_ok_and(|agent| agent.contains("Android"));
        window.is_secure_context()
            && !is_on_android
            && js_sys::Reflect::has(&window, &"Notification".into()).unwrap_or(false)
    })
}
