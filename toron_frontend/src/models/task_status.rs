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
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
