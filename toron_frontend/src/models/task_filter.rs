use super::{Task, TaskStatus};

/// Which tasks a list shows. Abandoned tasks are only in their own list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskFilter {
    /// `Doing` tasks first, then `Todo` tasks.
    Active,
    Backlog,
    Done,
    Abandoned,
}

impl TaskFilter {
    /// Keeps the tasks this filter shows, in display order (`Active` puts `Doing` before `Todo`;
    /// ties keep their original order).
    pub fn select(self, mut tasks: Vec<Task>) -> Vec<Task> {
        tasks.retain(|task| self.shows(task));
        if self == Self::Active {
            tasks.sort_by_key(|task| task.status != TaskStatus::Doing);
        }
        tasks
    }

    fn shows(self, task: &Task) -> bool {
        if task.is_abandoned() {
            return self == Self::Abandoned;
        }
        let status = task.status;
        match self {
            Self::Active => matches!(status, TaskStatus::Todo | TaskStatus::Doing),
            Self::Backlog => status == TaskStatus::Backlog,
            Self::Done => status == TaskStatus::Done,
            Self::Abandoned => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        SyncStatus, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskTitle, Timestamp,
    };

    fn task(id: &str, status: TaskStatus) -> Task {
        Task {
            id: TaskId::parse(id).expect("id"),
            title: TaskTitle::parse(id).expect("title"),
            description: TaskDescription::default(),
            status,
            schedule: TaskSchedule::default(),
            priority: TaskPriority::default(),
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(1),
            updated_at: Timestamp::from_millis(1),
            deleted_at: None,
            sync_status: SyncStatus::Pending,
        }
    }

    fn ids(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|task| task.id.as_str()).collect()
    }

    fn sample() -> Vec<Task> {
        vec![
            task("todo-1", TaskStatus::Todo),
            task("done-1", TaskStatus::Done),
            task("doing-1", TaskStatus::Doing),
            task("backlog-1", TaskStatus::Backlog),
            task("todo-2", TaskStatus::Todo),
            task("doing-2", TaskStatus::Doing),
        ]
    }

    #[test]
    fn active_shows_doing_first_then_todo_keeping_order() {
        let shown = TaskFilter::Active.select(sample());
        assert_eq!(ids(&shown), ["doing-1", "doing-2", "todo-1", "todo-2"]);
    }

    #[test]
    fn backlog_and_done_show_only_their_status() {
        assert_eq!(ids(&TaskFilter::Backlog.select(sample())), ["backlog-1"]);
        assert_eq!(ids(&TaskFilter::Done.select(sample())), ["done-1"]);
    }

    #[test]
    fn abandoned_tasks_are_only_in_their_own_list() {
        let mut tasks = sample();
        for task in &mut tasks {
            task.abandoned_at = Some(Timestamp::from_millis(9));
        }
        assert!(TaskFilter::Active.select(tasks.clone()).is_empty());
        assert!(TaskFilter::Backlog.select(tasks.clone()).is_empty());
        assert_eq!(
            ids(&TaskFilter::Done.select(tasks.clone())),
            ["done-1"],
            "a task finished after all is not abandoned"
        );
        assert_eq!(
            TaskFilter::Abandoned.select(tasks.clone()).len(),
            tasks.len() - 1
        );
    }
}
