use super::{Task, TaskStatus};

/// Something a captured task still lacks to be planned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MissingField {
    /// No day was chosen.
    Day,
}

impl Task {
    /// Returns what is still missing to plan the task.
    pub fn missing_fields(&self) -> Vec<MissingField> {
        self.schedule
            .first_day()
            .is_none()
            .then_some(MissingField::Day)
            .into_iter()
            .collect()
    }
}

/// Returns the captured `tasks` still to be sorted: open, not started, and never sorted before; oldest
/// first. A task stays in the list while its fields are filled in.
pub fn new_captures(mut tasks: Vec<Task>) -> Vec<Task> {
    tasks.retain(|task| {
        task.triaged_at.is_none() && task.is_open() && task.status != TaskStatus::Doing
    });
    tasks.sort_by_key(|task| task.created_at);
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_task, TaskSchedule, Timestamp};

    fn captured(id: &str, created_at: u64) -> Task {
        Task {
            created_at: Timestamp::from_millis(created_at),
            ..test_task(id)
        }
    }

    fn ids(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|task| task.id.as_str()).collect()
    }

    #[test]
    fn a_capture_older_than_the_last_triage_is_still_to_be_sorted() {
        let sorted = Task {
            triaged_at: Some(Timestamp::from_millis(400)),
            ..captured("sorted", 200)
        };
        let tasks = vec![
            captured("new", 500),
            sorted,
            captured("captured_offline", 300),
        ];
        assert_eq!(ids(&new_captures(tasks)), ["captured_offline", "new"]);
    }

    #[test]
    fn leaves_out_started_finished_and_abandoned_tasks() {
        let with_status = |status| Task {
            status,
            ..captured("other", 300)
        };
        let abandoned = Task {
            abandoned_at: Some(Timestamp::from_millis(400)),
            ..captured("abandoned", 300)
        };
        let tasks = vec![
            with_status(TaskStatus::Doing),
            with_status(TaskStatus::Done),
            abandoned,
        ];
        assert_eq!(new_captures(tasks), []);
    }

    #[test]
    fn a_dated_task_misses_nothing_but_stays_listed() {
        let undated = captured("a", 300);
        assert_eq!(undated.missing_fields(), [MissingField::Day]);
        let dated = Task {
            schedule: TaskSchedule::parse("deadline:2027-01-03").expect("schedule"),
            status: TaskStatus::Todo,
            ..undated
        };
        assert_eq!(dated.missing_fields(), []);
        assert_eq!(ids(&new_captures(vec![dated])), ["a"]);
    }
}
