use super::{DayPart, LocalDate, LocalDateTime, Task, TaskSchedule};

const POSTPONED_BY_DAYS: i64 = 7;

impl Task {
    /// Gives the task a new schedule on `today`. A task planned for today or earlier and moved to a
    /// later day is carried over: it remembers the first day it was planned for.
    pub fn reschedule(&mut self, schedule: TaskSchedule, today: LocalDate) {
        let was_due = self.schedule.last_day().is_some_and(|day| day <= today);
        let moves_later = schedule.first_day() > self.schedule.first_day();
        if was_due && moves_later && self.carried_from.is_none() {
            self.carried_from = self.schedule.first_day();
        }
        self.schedule = schedule;
    }

    /// Returns the day the open task was first planned for, when it was carried over since.
    pub fn carried_over_from(&self) -> Option<LocalDate> {
        self.carried_from.filter(|_| self.is_open())
    }

    fn is_left_over(&self, day: LocalDate, now: LocalDateTime) -> bool {
        self.is_open()
            && self.schedule.last_day().is_some_and(|last_day| {
                let over_at = self.schedule.end_time().unwrap_or(LocalDateTime {
                    date: last_day,
                    time: DayPart::evening_start(),
                });
                last_day < day && over_at <= now
            })
    }
}

/// Returns the unfinished `tasks` of the days before `day` at the moment `now`, earliest day first,
/// then the most important. What is planned for later today is not one of them yet, nor is what has
/// no time today before the evening.
pub fn leftovers(mut tasks: Vec<Task>, day: LocalDate, now: LocalDateTime) -> Vec<Task> {
    tasks.retain(|task| task.is_left_over(day, now));
    tasks.sort_by_key(|task| (task.schedule.last_day(), task.priority));
    tasks
}

/// Returns the day a task is postponed to when `day` is being planned: one week later.
pub fn postponed_day(day: LocalDate) -> LocalDate {
    day.plus_days(POSTPONED_BY_DAYS).unwrap_or(day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_task, TaskPriority, TaskStatus, Timestamp};

    fn day(raw: &str) -> LocalDate {
        LocalDate::parse(raw).expect("day")
    }

    fn now() -> LocalDateTime {
        LocalDateTime::parse("2027-01-06T20:00").expect("moment")
    }

    fn scheduled(id: &str, schedule: &str) -> Task {
        Task {
            status: TaskStatus::Todo,
            schedule: TaskSchedule::parse(schedule).expect("schedule"),
            ..test_task(id)
        }
    }

    #[test]
    fn a_due_task_moved_later_remembers_its_first_day() {
        let today = day("2027-01-06");
        for (from, to, expected) in [
            (
                "deadline:2027-01-05",
                "deadline:2027-01-06",
                Some("2027-01-05"),
            ),
            (
                "at:2027-01-06T09:00",
                "at:2027-01-07T09:00",
                Some("2027-01-06"),
            ),
            (
                "window:2027-01-04T09:00/2027-01-05T10:00",
                "deadline:2027-01-07",
                Some("2027-01-04"),
            ),
            ("deadline:2027-01-08", "deadline:2027-01-09", None),
            ("at:2027-01-06T09:00", "at:2027-01-06T10:00", None),
            ("deadline:2027-01-05", "whenever", None),
            ("whenever", "deadline:2027-01-07", None),
        ] {
            let mut task = scheduled("t", from);
            task.reschedule(TaskSchedule::parse(to).expect("schedule"), today);
            assert_eq!(task.schedule.to_string(), to);
            assert_eq!(task.carried_from, expected.map(day), "{from} to {to}");
        }
    }

    #[test]
    fn the_first_day_is_kept_when_carried_over_again() {
        let mut task = scheduled("t", "deadline:2027-01-04");
        task.reschedule(TaskSchedule::Deadline(day("2027-01-05")), day("2027-01-04"));
        task.reschedule(TaskSchedule::Deadline(day("2027-01-06")), day("2027-01-05"));
        assert_eq!(task.carried_over_from(), Some(day("2027-01-04")));
        task.status = TaskStatus::Done;
        assert_eq!(task.carried_over_from(), None);
    }

    #[test]
    fn leftovers_are_the_open_tasks_of_the_days_before() {
        let tasks = vec![
            scheduled("tomorrow", "deadline:2027-01-07"),
            scheduled("today", "deadline:2027-01-06"),
            Task {
                priority: TaskPriority::P1,
                ..scheduled("important", "at:2027-01-06T09:00")
            },
            scheduled("old", "deadline:2026-12-30"),
            scheduled("tonight", "at:2027-01-06T21:00"),
            scheduled("running", "window:2027-01-06T19:00/2027-01-06T20:30"),
            scheduled("undated", "whenever"),
            Task {
                status: TaskStatus::Done,
                ..scheduled("done", "deadline:2027-01-05")
            },
            Task {
                abandoned_at: Some(Timestamp::from_millis(1)),
                ..scheduled("abandoned", "deadline:2027-01-05")
            },
        ];
        let ids = |day: LocalDate| -> Vec<String> {
            leftovers(tasks.clone(), day, now())
                .iter()
                .map(|task| task.id.to_string())
                .collect()
        };
        assert_eq!(ids(day("2027-01-07")), ["old", "important", "today"]);
        assert_eq!(ids(day("2027-01-06")), ["old"]);
    }

    #[test]
    fn the_tasks_of_today_are_not_left_over_before_the_evening() {
        let tasks = vec![
            scheduled("today", "deadline:2027-01-06"),
            scheduled("this_morning", "at:2027-01-06T08:00"),
            scheduled("yesterday", "deadline:2027-01-05"),
        ];
        let ids = |now: &str| -> Vec<String> {
            let now = LocalDateTime::parse(now).expect("moment");
            leftovers(tasks.clone(), day("2027-01-07"), now)
                .iter()
                .map(|task| task.id.to_string())
                .collect()
        };
        assert_eq!(ids("2027-01-06T09:00"), ["yesterday", "this_morning"]);
        assert_eq!(ids("2027-01-06T17:59"), ["yesterday", "this_morning"]);
        assert_eq!(
            ids("2027-01-06T18:00"),
            ["yesterday", "today", "this_morning"]
        );
    }

    #[test]
    fn postpones_by_one_week() {
        assert_eq!(postponed_day(day("2026-12-28")), day("2027-01-04"));
    }
}
