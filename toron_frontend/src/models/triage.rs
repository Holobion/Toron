use super::{Task, TaskStatus, Timestamp};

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

/// Returns the open tasks to sort: those captured after `last_triage` (all of them when there was
/// none) and not started, oldest first. A task stays in the list while its fields are filled in.
pub fn new_captures(tasks: &[Task], last_triage: Option<Timestamp>) -> Vec<Task> {
    let mut captures: Vec<Task> = tasks
        .iter()
        .filter(|task| task.is_open() && task.status != TaskStatus::Doing)
        .filter(|task| last_triage.is_none_or(|triaged_at| task.created_at > triaged_at))
        .cloned()
        .collect();
    captures.sort_by_key(|task| task.created_at);
    captures
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_task, TaskSchedule};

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
    fn lists_what_was_captured_since_the_last_triage() {
        let tasks = [
            captured("new", 300),
            captured("newer", 400),
            captured("old", 200),
        ];
        assert_eq!(ids(&new_captures(&tasks, None)), ["old", "new", "newer"]);
        let since = Some(Timestamp::from_millis(200));
        assert_eq!(ids(&new_captures(&tasks, since)), ["new", "newer"]);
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
        let tasks = [
            with_status(TaskStatus::Doing),
            with_status(TaskStatus::Done),
            abandoned,
        ];
        assert_eq!(new_captures(&tasks, None), []);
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
        assert_eq!(ids(&new_captures(&[dated], None)), ["a"]);
    }
}
