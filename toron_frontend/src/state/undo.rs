use crate::models::Task;

/// What the user just did to one or more tasks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UndoableAction {
    Abandoned,
    Finished,
    Kept,
    Picked,
    Postponed,
}

/// The latest action that can be undone: the tasks as they were before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Undo {
    pub action: UndoableAction,
    pub previous: Vec<Task>,
}
