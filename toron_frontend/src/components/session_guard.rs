use crate::{
    components::{ReminderWatcher, SyncIndicator},
    models::UserId,
    state::{provide_reminder_access, provide_task_store, use_session_store},
    Route,
};
use dioxus::prelude::*;

/// Layout of the pages that need a signed-in user: anyone else is sent to the sign-in page.
#[component]
pub fn RequireSession() -> Element {
    let sessions = use_session_store();
    let navigator = use_navigator();
    use_effect(move || {
        if sessions.current().is_none() {
            navigator.replace(Route::SignIn {});
        }
    });

    match sessions.current() {
        Some(session) => rsx! {
            UserWorkspace { key: "{session.user_id.as_str()}", user_id: session.user_id }
        },
        None => rsx! {},
    }
}

/// The pages of one signed-in user, with that user's task store.
#[component]
fn UserWorkspace(user_id: UserId) -> Element {
    let store = provide_task_store(&user_id);
    provide_reminder_access();
    rsx! {
        span { id: "local-writes", hidden: true, "data-pending": "{store.is_saving()}" }
        SyncIndicator {}
        ReminderWatcher {}
        Outlet::<Route> {}
    }
}

/// Layout of the sign-in and sign-up pages: a signed-in user is sent to their tasks.
#[component]
pub fn RequireSignedOut() -> Element {
    let sessions = use_session_store();
    let navigator = use_navigator();
    use_effect(move || {
        if sessions.current().is_some() {
            navigator.replace(Route::Home {});
        }
    });
    rsx! { Outlet::<Route> {} }
}
