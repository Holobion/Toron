use super::{LocalDate, Task, TaskId, TaskPriority, TaskSchedule, TaskStatus, Timestamp};
use std::cmp::Reverse;

/// How close to the planned day a deadline makes a task worth suggesting before any other.
const URGENT_WITHIN_DAYS: i64 = 2;

/// The open tasks that matter when planning a day, each list in display order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayAgenda {
    /// What is already to be done that day, the most important first.
    pub planned: Vec<Task>,
    /// What could be done that day too, the best suggestion first.
    pub suggestions: Vec<Task>,
    /// What could be done that day and is marked "to deepen", apart from `suggestions` so that it is
    /// not lost among them; the best suggestion first.
    pub to_deepen: Vec<Task>,
}

impl DayAgenda {
    /// Sorts `tasks` for the planning of `day`. A task in progress belongs to any day. Only tasks
    /// that can move are suggested: those with a later deadline or without a date.
    pub fn of(tasks: Vec<Task>, day: LocalDate) -> Self {
        let mut agenda = Self::default();
        for task in tasks.into_iter().filter(Task::is_open) {
            if is_planned(&task, day) {
                agenda.planned.push(task);
            } else if is_movable(&task, day) {
                if task.is_to_deepen() {
                    agenda.to_deepen.push(task);
                } else {
                    agenda.suggestions.push(task);
                }
            }
        }
        agenda.planned.sort_by_key(|task| {
            let time = task.schedule.start_time();
            (task.priority, time.is_none(), time)
        });
        for tasks in [&mut agenda.suggestions, &mut agenda.to_deepen] {
            tasks.sort_by_key(|task| suggestion_order(task, day));
        }
        agenda
    }

    /// Returns the most important task of the day: `chosen` while it is still planned, otherwise the
    /// planned task with the highest priority.
    pub fn top_task(&self, chosen: Option<&TaskId>) -> Option<&Task> {
        self.planned
            .iter()
            .find(|task| Some(&task.id) == chosen)
            .or(self.planned.first())
    }
}

fn is_planned(task: &Task, day: LocalDate) -> bool {
    match (task.schedule.first_day(), task.schedule.last_day()) {
        (Some(first), Some(last)) if first <= day && day <= last => true,
        (Some(first), _) => task.status == TaskStatus::Doing && first <= day,
        (None, _) => task.status == TaskStatus::Doing,
    }
}

fn is_movable(task: &Task, day: LocalDate) -> bool {
    match task.schedule {
        TaskSchedule::Whenever => true,
        TaskSchedule::Deadline(due) => due > day,
        TaskSchedule::At(_) | TaskSchedule::Window(_) => false,
    }
}

/// Returns the sort key of a suggested task: deadlines that are close come first, then the most
/// important task, the earliest deadline, and the task that has been waiting for the longest time.
fn suggestion_order(
    task: &Task,
    day: LocalDate,
) -> (
    Reverse<bool>,
    TaskPriority,
    bool,
    Option<LocalDate>,
    Timestamp,
) {
    let due = task.schedule.last_day();
    let is_urgent = due.is_some_and(|due| day.days_until(due) <= URGENT_WITHIN_DAYS);
    (
        Reverse(is_urgent),
        task.priority,
        due.is_none(),
        due,
        task.created_at,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::test_task;

    fn day() -> LocalDate {
        LocalDate::parse("2027-01-05").expect("day")
    }

    fn task(id: &str, schedule: &str, priority: TaskPriority) -> Task {
        Task {
            schedule: TaskSchedule::parse(schedule).expect("schedule"),
            priority,
            status: TaskStatus::Todo,
            ..test_task(id)
        }
    }

    fn ids(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|task| task.id.as_str()).collect()
    }

    #[test]
    fn suggests_close_deadlines_then_priorities() {
        let agenda = DayAgenda::of(
            vec![
                task("undated", "whenever", TaskPriority::P3),
                task("friday", "deadline:2027-01-08", TaskPriority::P3),
                task("important", "whenever", TaskPriority::P1),
                task("close", "deadline:2027-01-07", TaskPriority::P5),
                task("late", "deadline:2027-01-04", TaskPriority::P1),
                task("meeting", "at:2027-01-06T10:00", TaskPriority::P1),
            ],
            day(),
        );
        assert_eq!(
            ids(&agenda.suggestions),
            ["close", "important", "friday", "undated"]
        );
        assert!(agenda.planned.is_empty());
        assert_eq!(agenda.top_task(None), None);
    }

    #[test]
    fn proposes_the_tasks_to_deepen_apart() {
        let marked = |id: &str, schedule: &str, priority| Task {
            to_deepen_since: Some(Timestamp::from_millis(1)),
            ..task(id, schedule, priority)
        };
        let agenda = DayAgenda::of(
            vec![
                marked("idea", "whenever", TaskPriority::P3),
                marked("close", "deadline:2027-01-06", TaskPriority::P4),
                marked("planned", "deadline:2027-01-05", TaskPriority::P3),
                marked("meeting", "at:2027-01-06T10:00", TaskPriority::P3),
                task("other", "whenever", TaskPriority::P1),
            ],
            day(),
        );
        assert_eq!(ids(&agenda.to_deepen), ["close", "idea"]);
        assert_eq!(ids(&agenda.suggestions), ["other"]);
        assert_eq!(ids(&agenda.planned), ["planned"]);
    }

    #[test]
    fn lists_what_is_planned_that_day() {
        let agenda = DayAgenda::of(
            vec![
                task("any time", "deadline:2027-01-05", TaskPriority::P2),
                task("timed", "at:2027-01-05T09:00", TaskPriority::P2),
                task(
                    "trip",
                    "window:2027-01-04T08:00/2027-01-06T20:00",
                    TaskPriority::P4,
                ),
                Task {
                    status: TaskStatus::Doing,
                    ..task("started", "whenever", TaskPriority::P1)
                },
                Task {
                    abandoned_at: Some(Timestamp::from_millis(1)),
                    ..task("abandoned", "deadline:2027-01-05", TaskPriority::P1)
                },
                Task {
                    status: TaskStatus::Done,
                    ..task("done", "deadline:2027-01-05", TaskPriority::P1)
                },
            ],
            day(),
        );
        assert_eq!(
            ids(&agenda.planned),
            ["started", "timed", "any time", "trip"]
        );
        assert!(agenda.suggestions.is_empty());
    }

    #[test]
    fn the_chosen_task_is_the_top_one_while_it_is_planned() {
        let agenda = DayAgenda::of(
            vec![
                task("first", "deadline:2027-01-05", TaskPriority::P1),
                task("second", "deadline:2027-01-05", TaskPriority::P4),
                task("other day", "deadline:2027-01-09", TaskPriority::P1),
            ],
            day(),
        );
        let top = |id: &str| {
            let chosen = TaskId::parse(id).expect("id");
            agenda
                .top_task(Some(&chosen))
                .map(|task| task.id.to_string())
        };
        assert_eq!(top("second").as_deref(), Some("second"));
        assert_eq!(top("other day").as_deref(), Some("first"));
    }
}
