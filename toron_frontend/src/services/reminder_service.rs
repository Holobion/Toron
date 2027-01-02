use super::Clock;
use crate::{
    models::{planning_reminder, task_reminder, LocalDateTime, Reminder, Task, UserId},
    repositories::ReminderRepository,
    storage::StorageError,
};

/// Reminder use cases of one user.
pub struct ReminderService<R, C> {
    owner: UserId,
    repository: R,
    clock: C,
}

impl<R, C> ReminderService<R, C>
where
    R: ReminderRepository,
    C: Clock,
{
    pub fn new(owner: UserId, repository: R, clock: C) -> Self {
        Self {
            owner,
            repository,
            clock,
        }
    }

    /// Returns the reminders to show at `now` that no device has shown yet: those of `tasks`, and
    /// the end-of-day one when something `needs_planning`.
    pub fn due(&self, tasks: &[Task], needs_planning: bool, now: LocalDateTime) -> Vec<Reminder> {
        let planning = needs_planning.then(|| planning_reminder(&self.owner, now));
        tasks
            .iter()
            .filter_map(|task| task_reminder(&self.owner, task))
            .chain(planning)
            .filter(|reminder| reminder.is_due(now) && !self.repository.was_shown(reminder.id))
            .collect()
    }

    /// Records that `reminder` was just shown, so that no device shows it again.
    ///
    /// Returns a [`StorageError`] when it cannot be stored.
    pub fn record(&mut self, reminder: &Reminder) -> Result<(), StorageError> {
        self.repository.record(reminder, self.clock.now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        models::{test_task, ReminderId, ReminderSubject, TaskSchedule, Timestamp},
        services::StepClock,
    };

    #[derive(Default)]
    struct ShownReminders(Vec<(ReminderId, Timestamp)>);

    impl ReminderRepository for ShownReminders {
        fn was_shown(&self, id: ReminderId) -> bool {
            self.0.iter().any(|(shown, _)| *shown == id)
        }

        fn record(&mut self, reminder: &Reminder, shown_at: Timestamp) -> Result<(), StorageError> {
            self.0.push((reminder.id, shown_at));
            Ok(())
        }
    }

    fn service() -> ReminderService<ShownReminders, StepClock> {
        ReminderService::new(
            UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner"),
            ShownReminders::default(),
            StepClock::starting_at(100),
        )
    }

    fn moment(raw: &str) -> LocalDateTime {
        LocalDateTime::parse(raw).expect("moment")
    }

    #[test]
    fn a_task_is_reminded_once_per_moment() {
        let mut service = service();
        let mut task = test_task("t");
        task.schedule = TaskSchedule::At(moment("2027-01-04T14:00"));
        let now = moment("2027-01-04T14:01");
        let due = service.due(&[task.clone()], false, now);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].subject, ReminderSubject::Task(task.id.clone()));

        service.record(&due[0]).expect("recorded");
        assert!(service.due(&[task.clone()], false, now).is_empty());

        task.schedule = TaskSchedule::At(moment("2027-01-04T16:00"));
        let later = moment("2027-01-04T16:00");
        assert_eq!(service.due(&[task], false, later).len(), 1);
    }

    #[test]
    fn the_end_of_the_day_is_reminded_when_something_needs_planning() {
        let service = service();
        let evening = moment("2027-01-04T18:05");
        assert!(service.due(&[], false, evening).is_empty());
        assert!(service
            .due(&[], true, moment("2027-01-04T17:00"))
            .is_empty());
        let due = service.due(&[], true, evening);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].subject, ReminderSubject::Planning);
        assert_eq!(due[0].due_at, moment("2027-01-04T18:00"));
    }
}
