use super::{DayPart, LocalDateTime, ReminderId, Task, TaskId, TaskSchedule, TaskStatus, UserId};

/// A reminder about a task is useless long after its time: the device was asleep or offline.
const TASK_REMINDER_LASTS_MINUTES: i64 = 30;
/// The evening can still be used to plan the next day a few hours later.
const PLANNING_REMINDER_LASTS_MINUTES: i64 = 3 * 60;

/// What a reminder is about.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReminderSubject {
    /// A task planned at a precise time.
    Task(TaskId),
    /// Planning the next day.
    Planning,
}

/// Something to remind the user of at a local date and time. It is not stored until it is shown:
/// it follows from the schedule of the tasks.
#[derive(Clone, Debug, PartialEq)]
pub struct Reminder {
    pub id: ReminderId,
    pub subject: ReminderSubject,
    pub due_at: LocalDateTime,
}

impl Reminder {
    /// Builds the reminder of `owner` about `subject` at `due_at`.
    pub fn new(owner: &UserId, subject: ReminderSubject, due_at: LocalDateTime) -> Self {
        Self {
            id: ReminderId::for_moment(owner, &subject, due_at),
            subject,
            due_at,
        }
    }

    /// Returns whether the reminder is to be shown at `now`: its time has come, and not too long
    /// ago.
    pub fn is_due(&self, now: LocalDateTime) -> bool {
        let lasts = match self.subject {
            ReminderSubject::Task(_) => TASK_REMINDER_LASTS_MINUTES,
            ReminderSubject::Planning => PLANNING_REMINDER_LASTS_MINUTES,
        };
        (0..=lasts).contains(&self.due_at.minutes_until(now))
    }
}

/// Returns the reminder of `owner` about `task`, if it starts at a precise time and is not started.
pub fn task_reminder(owner: &UserId, task: &Task) -> Option<Reminder> {
    let starts_at = match task.schedule {
        TaskSchedule::At(moment) => moment,
        TaskSchedule::Window(window) => window.start(),
        TaskSchedule::Deadline(_) | TaskSchedule::Whenever => return None,
    };
    let is_waiting = task.is_open() && task.status != TaskStatus::Doing;
    is_waiting.then(|| Reminder::new(owner, ReminderSubject::Task(task.id.clone()), starts_at))
}

/// Returns the end-of-day reminder of `owner` for the day of `now`, when the evening starts.
pub fn planning_reminder(owner: &UserId, now: LocalDateTime) -> Reminder {
    let evening = now.date.at(DayPart::evening_start());
    Reminder::new(owner, ReminderSubject::Planning, evening)
}

/// Returns how many of `tasks` are waiting for a day: open, not started and without a date.
pub fn undated_count(tasks: &[Task]) -> usize {
    tasks
        .iter()
        .filter(|task| task.is_open() && task.status != TaskStatus::Doing)
        .filter(|task| task.schedule == TaskSchedule::Whenever)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_task, Timestamp};

    fn owner() -> UserId {
        UserId::parse("99999999-9999-4999-8999-999999999999").expect("owner")
    }

    fn moment(raw: &str) -> LocalDateTime {
        LocalDateTime::parse(raw).expect("moment")
    }

    fn scheduled(schedule: &str) -> Task {
        Task {
            schedule: TaskSchedule::parse(schedule).expect("schedule"),
            ..test_task("t")
        }
    }

    #[test]
    fn a_task_with_a_time_is_reminded_when_it_starts() {
        for (schedule, expected) in [
            ("at:2027-01-04T14:00", Some("2027-01-04T14:00")),
            (
                "window:2027-01-04T09:00/2027-01-05T10:00",
                Some("2027-01-04T09:00"),
            ),
            ("deadline:2027-01-04", None),
            ("whenever", None),
        ] {
            let reminder = task_reminder(&owner(), &scheduled(schedule));
            assert_eq!(
                reminder.map(|reminder| reminder.due_at),
                expected.map(moment),
                "{schedule}"
            );
        }
    }

    #[test]
    fn finished_started_and_abandoned_tasks_are_not_reminded() {
        let task = scheduled("at:2027-01-04T14:00");
        for status in [TaskStatus::Done, TaskStatus::Doing] {
            let task = Task {
                status,
                ..task.clone()
            };
            assert_eq!(task_reminder(&owner(), &task), None);
        }
        let abandoned = Task {
            abandoned_at: Some(Timestamp::from_millis(1)),
            ..task
        };
        assert_eq!(task_reminder(&owner(), &abandoned), None);
    }

    #[test]
    fn a_reminder_is_due_from_its_time_and_for_a_while() {
        let task = task_reminder(&owner(), &scheduled("at:2027-01-04T23:50")).expect("reminder");
        for (now, expected) in [
            ("2027-01-04T23:49", false),
            ("2027-01-04T23:50", true),
            ("2027-01-05T00:20", true),
            ("2027-01-05T00:21", false),
            ("2027-01-06T23:50", false),
        ] {
            assert_eq!(task.is_due(moment(now)), expected, "{now}");
        }
        for (now, expected) in [
            ("2027-01-04T17:59", false),
            ("2027-01-04T18:00", true),
            ("2027-01-04T21:00", true),
            ("2027-01-04T21:01", false),
        ] {
            let now = moment(now);
            assert_eq!(planning_reminder(&owner(), now).is_due(now), expected);
        }
    }

    #[test]
    fn another_time_is_another_reminder() {
        let first = task_reminder(&owner(), &scheduled("at:2027-01-04T14:00"));
        let moved = task_reminder(&owner(), &scheduled("at:2027-01-04T15:00"));
        assert_ne!(
            first.map(|reminder| reminder.id),
            moved.map(|reminder| reminder.id)
        );
    }

    #[test]
    fn counts_the_open_tasks_without_a_date() {
        let started = Task {
            status: TaskStatus::Doing,
            ..scheduled("whenever")
        };
        let tasks = [
            scheduled("whenever"),
            scheduled("deadline:2027-01-04"),
            started,
        ];
        assert_eq!(undated_count(&tasks), 1);
    }
}
