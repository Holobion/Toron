use crate::models::{ContributionId, TaskId};

/// A source of new task identifiers.
pub trait IdGenerator {
    /// Returns an identifier that no earlier call returned.
    fn next_task_id(&mut self) -> TaskId;

    /// Returns a contribution identifier that no earlier call returned.
    fn next_contribution_id(&mut self) -> ContributionId;
}

#[cfg(test)]
/// Generates `task-1`, `task-2`, ... and `contribution-1`, ... (unique within one run only).
#[derive(Clone, Debug, Default)]
pub struct SequentialIdGenerator {
    task_counter: u64,
    contribution_counter: u64,
}

#[cfg(test)]
impl IdGenerator for SequentialIdGenerator {
    fn next_task_id(&mut self) -> TaskId {
        self.task_counter += 1;
        TaskId::parse(&format!("task-{}", self.task_counter))
            .expect("generated ids are never empty")
    }

    fn next_contribution_id(&mut self) -> ContributionId {
        self.contribution_counter += 1;
        ContributionId::parse(&format!("contribution-{}", self.contribution_counter))
            .expect("generated ids are never empty")
    }
}
