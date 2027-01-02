use super::{LocalDate, Task, TaskId, TaskPriority, TaskStatus, TimeOfDay};

const UPCOMING_DAYS: i64 = 7;

/// The part of a [`DayPlan`] a task belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DaySlot {
    /// In progress, or dated today or earlier.
    Today,
    /// Dated one of the seven days that follow.
    Upcoming,
    /// Planned (`Todo`) but without a date.
    Undated,
}

/// The unfinished tasks to look at on a given day, each list in display order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayPlan {
    pub today: Vec<Task>,
    /// The most important task of the day, first of `today`, unless it is finished.
    pub top_task: Option<TaskId>,
    pub upcoming: Vec<Task>,
    /// The tasks to deepen that are in no list above, the most important first, then the one marked
    /// for the longest time.
    pub to_deepen: Vec<Task>,
    pub undated_count: usize,
}

impl DaySlot {
    /// Returns where `task` is in the plan of the day `today`, or `None` when it is finished or abandoned,
    /// later than the coming days, or an undated draft of the backlog.
    pub fn of(task: &Task, today: LocalDate) -> Option<Self> {
        if !task.is_open() {
            return None;
        }
        if task.status == TaskStatus::Doing {
            return Some(Self::Today);
        }
        match task.schedule.first_day().map(|day| today.days_until(day)) {
            Some(days) if days <= 0 => Some(Self::Today),
            Some(days) if days <= UPCOMING_DAYS => Some(Self::Upcoming),
            Some(_) => None,
            None => (task.status == TaskStatus::Todo).then_some(Self::Undated),
        }
    }
}

impl DayPlan {
    /// Sorts `tasks` into the plan of the day `today`. The most important task `top_task` comes
    /// first when it is to be done today. In each list, the earliest due day then comes first, then the most important task, then the earliest time; ties keep their order.
    pub fn of(tasks: Vec<Task>, today: LocalDate, top_task: Option<&TaskId>) -> Self {
        let mut plan = Self::default();
        for task in tasks {
            let slot = DaySlot::of(&task, today);
            if slot == Some(DaySlot::Undated) {
                plan.undated_count += 1;
            }
            match slot {
                Some(DaySlot::Today) => plan.today.push(task),
                Some(DaySlot::Upcoming) => plan.upcoming.push(task),
                Some(DaySlot::Undated) | None if task.is_to_deepen() => plan.to_deepen.push(task),
                Some(DaySlot::Undated) | None => {}
            }
        }
        plan.today.sort_by_key(|task| {
            let due = task.schedule.last_day().unwrap_or(today).min(today);
            (Some(&task.id) != top_task, order_within(due, task))
        });
        plan.top_task = plan
            .today
            .first()
            .map(|task| task.id.clone())
            .filter(|id| Some(id) == top_task);
        plan.upcoming
            .sort_by_key(|task| order_within(task.schedule.first_day().unwrap_or(today), task));
        plan.to_deepen
            .sort_by_key(|task| (task.priority, task.to_deepen_since));
        plan
    }
}

/// Returns the sort key of `task` among tasks due on a day; a task without a time comes last.
fn order_within(due: LocalDate, task: &Task) -> (LocalDate, TaskPriority, bool, Option<TimeOfDay>) {
    let time = task.schedule.start_time();
    (due, task.priority, time.is_none(), time)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SyncStatus, TaskDescription, TaskId, TaskSchedule, TaskTitle, Timestamp};

    fn today() -> LocalDate {
        LocalDate::parse("2027-01-02").expect("date")
    }

    fn task(name: &str, status: TaskStatus, schedule: &str, priority: TaskPriority) -> Task {
        Task {
            id: TaskId::parse(name).expect("id"),
            title: TaskTitle::parse(name).expect("title"),
            description: TaskDescription::default(),
            status,
            schedule: TaskSchedule::parse(schedule).expect(schedule),
            priority,
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Synced,
        }
    }

    fn todo(name: &str, schedule: &str, priority: TaskPriority) -> Task {
        task(name, TaskStatus::Todo, schedule, priority)
    }

    fn slot(status: TaskStatus, schedule: &str) -> Option<DaySlot> {
        DaySlot::of(&task("t", status, schedule, TaskPriority::P3), today())
    }

    fn names(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|task| task.id.as_str()).collect()
    }

    #[test]
    fn places_a_task_by_its_first_day() {
        for (schedule, expected) in [
            ("deadline:2026-12-20", Some(DaySlot::Today)),
            ("deadline:2027-01-02", Some(DaySlot::Today)),
            ("at:2027-01-02T00:00", Some(DaySlot::Today)),
            (
                "window:2027-01-01T10:00/2027-01-05T10:00",
                Some(DaySlot::Today),
            ),
            ("at:2027-01-03T00:00", Some(DaySlot::Upcoming)),
            ("deadline:2027-01-09", Some(DaySlot::Upcoming)),
            ("deadline:2027-01-10", None),
            ("whenever", Some(DaySlot::Undated)),
        ] {
            assert_eq!(slot(TaskStatus::Todo, schedule), expected, "{schedule}");
        }
    }

    #[test]
    fn the_status_also_decides() {
        assert_eq!(slot(TaskStatus::Done, "deadline:2027-01-02"), None);
        assert_eq!(slot(TaskStatus::Backlog, "whenever"), None);
        assert_eq!(
            slot(TaskStatus::Backlog, "deadline:2027-01-02"),
            Some(DaySlot::Today)
        );
        for schedule in ["whenever", "deadline:2027-06-01"] {
            assert_eq!(slot(TaskStatus::Doing, schedule), Some(DaySlot::Today));
        }
    }

    #[test]
    fn today_shows_late_tasks_first_then_by_priority_then_by_time() {
        let plan = DayPlan::of(
            vec![
                todo("later-p2", "at:2027-01-02T18:00", TaskPriority::P2),
                todo("untimed-p2", "deadline:2027-01-02", TaskPriority::P2),
                todo("early-p2", "at:2027-01-02T09:00", TaskPriority::P2),
                todo("late-p5", "deadline:2027-01-01", TaskPriority::P5),
                todo("later-late-p1", "deadline:2026-12-31", TaskPriority::P1),
                task("doing-p1", TaskStatus::Doing, "whenever", TaskPriority::P1),
            ],
            today(),
            None,
        );
        assert_eq!(
            names(&plan.today),
            [
                "later-late-p1",
                "late-p5",
                "doing-p1",
                "early-p2",
                "later-p2",
                "untimed-p2"
            ]
        );
    }

    #[test]
    fn the_most_important_task_comes_first() {
        let tasks = vec![
            todo("late", "deadline:2027-01-01", TaskPriority::P1),
            todo("chosen", "deadline:2027-01-02", TaskPriority::P4),
            todo("tomorrow", "deadline:2027-01-03", TaskPriority::P1),
        ];
        let id_of = |title: &str| {
            let task = tasks.iter().find(|task| task.title.as_str() == title);
            task.map(|task| task.id.clone())
        };
        let plan = |title: &str| DayPlan::of(tasks.clone(), today(), id_of(title).as_ref());
        assert_eq!(names(&plan("chosen").today), ["chosen", "late"]);
        assert_eq!(plan("chosen").top_task, id_of("chosen"));
        assert_eq!(names(&plan("tomorrow").today), ["late", "chosen"]);
        assert_eq!(plan("tomorrow").top_task, None);
    }

    #[test]
    fn a_running_window_counts_as_due_today() {
        let window = "window:2026-12-30T10:00/2027-01-05T10:00";
        let plan = DayPlan::of(
            vec![
                todo("running-p3", window, TaskPriority::P3),
                todo("today-p1", "deadline:2027-01-02", TaskPriority::P1),
            ],
            today(),
            None,
        );
        assert_eq!(names(&plan.today), ["today-p1", "running-p3"]);
    }

    #[test]
    fn tasks_to_deepen_have_their_list_unless_they_are_planned_soon() {
        let marked = |name: &str, status, schedule: &str, priority, since| Task {
            to_deepen_since: Some(Timestamp::from_millis(since)),
            ..task(name, status, schedule, priority)
        };
        let (backlog, todo, done) = (TaskStatus::Backlog, TaskStatus::Todo, TaskStatus::Done);
        let plan = DayPlan::of(
            vec![
                marked("recent", backlog, "whenever", TaskPriority::P3, 9),
                marked("old", todo, "whenever", TaskPriority::P3, 1),
                marked("later", todo, "deadline:2027-03-01", TaskPriority::P1, 5),
                marked("today", todo, "deadline:2027-01-02", TaskPriority::P1, 2),
                marked("soon", todo, "deadline:2027-01-05", TaskPriority::P1, 2),
                marked("done", done, "whenever", TaskPriority::P1, 2),
                task("unmarked", backlog, "whenever", TaskPriority::P1),
            ],
            today(),
            None,
        );
        assert_eq!(names(&plan.to_deepen), ["later", "old", "recent"]);
        assert_eq!(names(&plan.today), ["today"]);
        assert_eq!(names(&plan.upcoming), ["soon"]);
        assert_eq!(plan.undated_count, 1);
    }

    #[test]
    fn the_coming_days_are_sorted_by_day_then_priority() {
        let plan = DayPlan::of(
            vec![
                todo("friday-p1", "deadline:2027-01-08", TaskPriority::P1),
                todo("monday-p4", "at:2027-01-04T09:00", TaskPriority::P4),
                todo("monday-p2", "deadline:2027-01-04", TaskPriority::P2),
                todo("undated", "whenever", TaskPriority::P1),
            ],
            today(),
            None,
        );
        assert_eq!(
            names(&plan.upcoming),
            ["monday-p2", "monday-p4", "friday-p1"]
        );
        assert_eq!(plan.undated_count, 1);
        assert!(plan.today.is_empty());
    }
}
