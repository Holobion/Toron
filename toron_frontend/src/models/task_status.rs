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
}
