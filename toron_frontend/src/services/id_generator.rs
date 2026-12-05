use crate::models::TaskId;

/// A source of new task identifiers.
pub trait IdGenerator {
    /// Returns an identifier that no earlier call returned.
    fn next_task_id(&mut self) -> TaskId;
}

/// Generates `task-1`, `task-2`, ... (unique within one run only).
#[derive(Clone, Debug, Default)]
pub struct SequentialIdGenerator {
    counter: u64,
}

impl IdGenerator for SequentialIdGenerator {
    fn next_task_id(&mut self) -> TaskId {
        self.counter += 1;
        TaskId::parse(&format!("task-{}", self.counter)).expect("generated ids are never empty")
    }
}
