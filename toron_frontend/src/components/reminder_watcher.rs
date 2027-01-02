use crate::{
    models::ReminderSubject,
    state::{use_reminder_access, use_task_store, watch_reminders},
    Route,
};
use dioxus::prelude::*;
use futures::StreamExt;

/// Shows the reminders while the app is open, and opens the page a clicked one is about. Renders
/// nothing.
#[component]
pub fn ReminderWatcher() -> Element {
    let store = use_task_store();
    let access = use_reminder_access();
    let navigator = use_navigator();
    let opened = use_coroutine(
        move |mut subjects: UnboundedReceiver<ReminderSubject>| async move {
            while let Some(subject) = subjects.next().await {
                navigator.push(match subject {
                    ReminderSubject::Task(id) => Route::TaskPage { id },
                    ReminderSubject::Planning => Route::Planning {},
                });
            }
        },
    );
    use_future(move || {
        let clicks = opened.tx();
        watch_reminders(store, access, move |subject| {
            let _ = clicks.unbounded_send(subject);
        })
    });
    rsx! {}
}
