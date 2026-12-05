use super::{ContributionContent, ContributionId, SyncStatus, TaskId, Timestamp};

/// An entry in a task's activity log; `deleted_at` is set once it is soft deleted.
#[derive(Clone, Debug, PartialEq)]
pub struct Contribution {
    pub id: ContributionId,
    pub task_id: TaskId,
    pub content: ContributionContent,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub sync_status: SyncStatus,
}

impl Contribution {
    /// Returns whether the contribution has been soft deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
