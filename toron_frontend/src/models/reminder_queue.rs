use super::{Reminder, ReminderId, Timestamp};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

/// Decides when this page shows the reminders that are due, so that a reminder appears once.
///
/// The page the user is looking at shows a reminder at once. A page in the background waits for a
/// while first: if another device shows it meanwhile, the synchronization says so, and the reminder
/// is not due here any more.
#[derive(Debug)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only the browser build shows reminders")
)]
pub struct ReminderQueue {
    background_delay: Duration,
    waiting_since: HashMap<ReminderId, Timestamp>,
    handled: HashSet<ReminderId>,
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only the browser build shows reminders")
)]
impl ReminderQueue {
    /// Builds an empty queue where a page in the background waits for `background_delay`.
    pub fn new(background_delay: Duration) -> Self {
        Self {
            background_delay,
            waiting_since: HashMap::new(),
            handled: HashSet::new(),
        }
    }

    /// Returns which of the reminders `due` at the instant `now`, not shown anywhere yet, are to be
    /// shown by this page, and never returns them again.
    pub fn take_ready(
        &mut self,
        due: Vec<Reminder>,
        is_page_visible: bool,
        now: Timestamp,
    ) -> Vec<Reminder> {
        self.waiting_since
            .retain(|id, _| due.iter().any(|reminder| reminder.id == *id));
        let mut ready = Vec::new();
        for reminder in due {
            let since = *self.waiting_since.entry(reminder.id).or_insert(now);
            let has_waited = now.duration_since(since) >= self.background_delay;
            if (is_page_visible || has_waited) && self.handled.insert(reminder.id) {
                ready.push(reminder);
            }
        }
        ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{LocalDateTime, ReminderSubject, UserId};

    const DELAY: Duration = Duration::from_secs(20);

    fn reminder() -> Reminder {
        let owner = UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner");
        let due_at = LocalDateTime::parse("2027-01-04T18:00").expect("moment");
        Reminder::new(&owner, ReminderSubject::Planning, due_at)
    }

    fn at_second(second: u64) -> Timestamp {
        Timestamp::from_millis(second * 1_000)
    }

    #[test]
    fn a_visible_page_shows_a_reminder_at_once_and_only_once() {
        let mut queue = ReminderQueue::new(DELAY);
        let due = vec![reminder()];
        assert_eq!(queue.take_ready(due.clone(), true, at_second(0)), due);
        assert!(queue.take_ready(due, true, at_second(10)).is_empty());
    }

    #[test]
    fn a_page_in_the_background_waits_first() {
        let mut queue = ReminderQueue::new(DELAY);
        let due = vec![reminder()];
        assert!(queue
            .take_ready(due.clone(), false, at_second(0))
            .is_empty());
        assert!(queue
            .take_ready(due.clone(), false, at_second(19))
            .is_empty());
        assert_eq!(queue.take_ready(due.clone(), false, at_second(20)), due);
    }

    #[test]
    fn a_reminder_shown_elsewhere_meanwhile_is_dropped() {
        let mut queue = ReminderQueue::new(DELAY);
        assert!(queue
            .take_ready(vec![reminder()], false, at_second(0))
            .is_empty());
        assert!(queue
            .take_ready(Vec::new(), false, at_second(10))
            .is_empty());
        assert!(
            queue
                .take_ready(vec![reminder()], false, at_second(25))
                .is_empty(),
            "the wait starts again"
        );
    }
}
