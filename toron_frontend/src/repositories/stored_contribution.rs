use super::stored_task::{InvalidRecord, StoredSyncStatus};
use crate::models::{Contribution, ContributionContent, ContributionId, TaskId, Timestamp};
use serde::{Deserialize, Serialize};

/// The stored (JSON) shape of a [`Contribution`]: plain values, validated again when read back.
#[derive(Debug, Deserialize, Serialize)]
pub struct StoredContribution {
    id: String,
    task_id: String,
    content: String,
    created_at: u64,
    updated_at: u64,
    deleted_at: Option<u64>,
    sync_status: StoredSyncStatus,
}

impl From<&Contribution> for StoredContribution {
    fn from(contribution: &Contribution) -> Self {
        Self {
            id: contribution.id.to_string(),
            task_id: contribution.task_id.to_string(),
            content: contribution.content.as_str().to_owned(),
            created_at: contribution.created_at.as_millis(),
            updated_at: contribution.updated_at.as_millis(),
            deleted_at: contribution.deleted_at.map(Timestamp::as_millis),
            sync_status: (&contribution.sync_status).into(),
        }
    }
}

impl TryFrom<StoredContribution> for Contribution {
    type Error = InvalidRecord;

    /// Rebuilds a [`Contribution`], applying every domain rule again.
    ///
    /// Returns [`InvalidRecord`] when an id or the content breaks a rule.
    fn try_from(stored: StoredContribution) -> Result<Self, InvalidRecord> {
        Ok(Self {
            id: ContributionId::parse(&stored.id).map_err(|_| InvalidRecord)?,
            task_id: TaskId::parse(&stored.task_id).map_err(|_| InvalidRecord)?,
            content: ContributionContent::parse(&stored.content).map_err(|_| InvalidRecord)?,
            created_at: Timestamp::from_millis(stored.created_at),
            updated_at: Timestamp::from_millis(stored.updated_at),
            deleted_at: stored.deleted_at.map(Timestamp::from_millis),
            sync_status: stored.sync_status.into(),
        })
    }
}
