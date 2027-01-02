//! Reminder actions of the [`TaskStore`].
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only the browser build shows reminders")
)]

use super::TaskStore;
use crate::models::{undated_count, DayPart, LocalDateTime, Reminder};
use dioxus::prelude::*;

impl TaskStore {
    /// Returns the reminders to show at `now` that no device of the user has shown yet.
    pub fn due_reminders(&self, now: LocalDateTime) -> Vec<Reminder> {
        let next_day = DayPart::Evening.day_to_plan(now.date);
        let is_planned = self
            .daily_plan(next_day)
            .is_some_and(|plan| plan.is_completed());
        let tasks = self.tasks();
        let needs_planning =
            !is_planned && (undated_count(&tasks) > 0 || !self.leftovers(next_day).is_empty());
        self.reminders.peek().due(&tasks, needs_planning, now)
    }

    /// Records that `reminder` was just shown, so that no device of the user shows it again.
    ///
    /// A failure is kept in [`Self::last_error`].
    pub fn record_reminder(&self, reminder: &Reminder) {
        let mut reminders = self.reminders;
        let outcome = reminders.write().record(reminder);
        self.report_unreadable(outcome.err());
        self.bump();
    }
}
