/// Progress state of a task: `Backlog` (draft), then `Todo`, `Doing` and `Done`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code, reason = "reachable once status changes are in the UI")]
pub enum TaskStatus {
    Backlog,
    Todo,
    Doing,
    Done,
}

impl TaskStatus {
    /// Returns the status that follows `self`: `Backlog` → `Todo` → `Doing` → `Done`,
    /// and back to `Todo` after `Done` (reopening the task).
    pub fn next_step(self) -> Self {
        match self {
            Self::Backlog => Self::Todo,
            Self::Todo => Self::Doing,
            Self::Doing => Self::Done,
            Self::Done => Self::Todo,
        }
    }

    /// Returns `Todo` when `self` is `Done`, and `Done` for every other status.
    pub fn toggled_done(self) -> Self {
        if self.is_done() {
            Self::Todo
        } else {
            Self::Done
        }
    }

    /// Returns whether the task is finished.
    pub fn is_done(self) -> bool {
        self == Self::Done
    }

    /// Returns the lowercase name stored in the databases and sent to the backend (`backlog`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Done => "done",
        }
    }

    /// Parses a lowercase status name, as written by [`Self::as_str`].
    ///
    /// Returns `None` when `raw` names no status.
    pub fn from_name(raw: &str) -> Option<Self> {
        [Self::Backlog, Self::Todo, Self::Doing, Self::Done]
            .into_iter()
            .find(|status| status.as_str() == raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for status in [
            TaskStatus::Backlog,
            TaskStatus::Todo,
            TaskStatus::Doing,
            TaskStatus::Done,
        ] {
            assert_eq!(TaskStatus::from_name(status.as_str()), Some(status));
        }
        assert_eq!(TaskStatus::from_name("Done"), None);
    }

    #[test]
    fn only_done_is_done() {
        assert!(TaskStatus::Done.is_done());
        for status in [TaskStatus::Backlog, TaskStatus::Todo, TaskStatus::Doing] {
            assert!(!status.is_done());
        }
    }

    #[test]
    fn toggling_done_goes_between_done_and_todo() {
        assert_eq!(TaskStatus::Todo.toggled_done(), TaskStatus::Done);
        assert_eq!(TaskStatus::Doing.toggled_done(), TaskStatus::Done);
        assert_eq!(TaskStatus::Backlog.toggled_done(), TaskStatus::Done);
        assert_eq!(TaskStatus::Done.toggled_done(), TaskStatus::Todo);
    }

    #[test]
    fn steps_forward_and_reopens_after_done() {
        assert_eq!(TaskStatus::Backlog.next_step(), TaskStatus::Todo);
        assert_eq!(TaskStatus::Todo.next_step(), TaskStatus::Doing);
        assert_eq!(TaskStatus::Doing.next_step(), TaskStatus::Done);
        assert_eq!(TaskStatus::Done.next_step(), TaskStatus::Todo);
    }
}
