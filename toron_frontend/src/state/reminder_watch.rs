use super::{ReminderAccess, TaskStore};
use crate::models::ReminderSubject;

/// Shows the reminders of `store` when they are due, as long as the app stays open and `access`
/// allows it; `on_open` is called with the subject of a notification the user clicks. Never
/// returns.
#[cfg(target_arch = "wasm32")]
pub async fn watch(
    store: TaskStore,
    access: ReminderAccess,
    on_open: impl Fn(ReminderSubject) + Clone + 'static,
) {
    use crate::{
        models::ReminderQueue,
        notifications::{
            claim_for_this_page, is_page_visible, random_up_to, show_notification,
            NotificationAccess, ReminderMessage,
        },
        services::{local_now, Clock, SystemClock},
        sync::sleep,
    };
    use std::time::Duration;

    /// Leaves the time to learn what other devices showed while this page was closed.
    const SYNC_HEAD_START: Duration = Duration::from_secs(10);
    const CHECK_INTERVAL: Duration = Duration::from_secs(5);
    /// How long a page in the background lets another device show a reminder first.
    const BACKGROUND_DELAY: Duration = Duration::from_secs(15);
    /// Two devices in the background hardly ever wait for the same time.
    const LONGEST_EXTRA_DELAY: Duration = Duration::from_secs(30);

    let mut queue = ReminderQueue::new(BACKGROUND_DELAY + random_up_to(LONGEST_EXTRA_DELAY));
    sleep(SYNC_HEAD_START).await;
    loop {
        sleep(CHECK_INTERVAL).await;
        if access.refresh() != NotificationAccess::Granted || !store.is_loaded() {
            continue;
        }
        let due = store.due_reminders(local_now());
        for reminder in queue.take_ready(due, is_page_visible(), SystemClock.now()) {
            let Some(message) = ReminderMessage::of(&reminder, &store.tasks()) else {
                continue;
            };
            if !claim_for_this_page(&format!("toron-reminder-{}", reminder.id)).await {
                continue;
            }
            let (open, subject) = (on_open.clone(), reminder.subject.clone());
            if show_notification(&message, move || open(subject)) {
                store.record_reminder(&reminder);
            }
        }
    }
}

/// Native builds do not show reminders yet.
#[cfg(not(target_arch = "wasm32"))]
pub async fn watch(
    _store: TaskStore,
    _access: ReminderAccess,
    _on_open: impl Fn(ReminderSubject) + Clone + 'static,
) {
    std::future::pending::<()>().await;
}
