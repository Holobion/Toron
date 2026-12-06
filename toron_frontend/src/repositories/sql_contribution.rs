use super::stored_task::{InvalidRecord, StoredSyncStatus};
use crate::{
    models::{Contribution, ContributionContent, ContributionId, TaskId, Timestamp, UserId},
    sync::SqlStatement,
};
use serde::Deserialize;

/// Reads every contribution with its sync status (see [`super::sql_task::TASKS_QUERY`]).
pub const CONTRIBUTIONS_QUERY: &str = "SELECT c.id, c.task_id, c.content, \
     c.created_at, c.updated_at, c.deleted_at, \
     CASE \
       WHEN EXISTS (SELECT 1 FROM upload_failures f WHERE f.id = c.id) THEN 'failed' \
       WHEN EXISTS (SELECT 1 FROM ps_crud q WHERE json_extract(q.data, '$.id') = c.id) THEN 'pending' \
       ELSE 'synced' \
     END AS sync_status \
     FROM contributions c ORDER BY c.created_at, c.id";

const INSERT_CONTRIBUTION: &str = "INSERT INTO contributions \
     (id, task_id, owner_id, content, created_at, updated_at, deleted_at) \
     VALUES (?, ?, ?, ?, ?, ?, ?)";

const UPDATE_CONTRIBUTION: &str = "UPDATE contributions \
     SET content = ?, updated_at = ?, deleted_at = ? \
     WHERE id = ?";

/// A row of [`CONTRIBUTIONS_QUERY`], validated again by [`Contribution::try_from`].
#[derive(Debug, Deserialize)]
pub struct ContributionRow {
    id: String,
    task_id: Option<String>,
    content: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    deleted_at: Option<String>,
    sync_status: StoredSyncStatus,
}

impl TryFrom<ContributionRow> for Contribution {
    type Error = InvalidRecord;

    /// Rebuilds a [`Contribution`], applying every domain rule again.
    ///
    /// Returns [`InvalidRecord`] when a value is missing or breaks a rule.
    fn try_from(row: ContributionRow) -> Result<Self, InvalidRecord> {
        let timestamp = |raw: Option<String>| {
            raw.as_deref()
                .map(Timestamp::parse_rfc3339)
                .transpose()
                .map_err(|_| InvalidRecord)
        };
        Ok(Self {
            id: ContributionId::parse(&row.id).map_err(|_| InvalidRecord)?,
            task_id: TaskId::parse(&row.task_id.ok_or(InvalidRecord)?)
                .map_err(|_| InvalidRecord)?,
            content: ContributionContent::parse(&row.content.ok_or(InvalidRecord)?)
                .map_err(|_| InvalidRecord)?,
            created_at: timestamp(row.created_at)?.ok_or(InvalidRecord)?,
            updated_at: timestamp(row.updated_at)?.ok_or(InvalidRecord)?,
            deleted_at: timestamp(row.deleted_at)?,
            sync_status: row.sync_status.into(),
        })
    }
}

/// Returns the statement storing the new `contribution` of `owner`.
pub fn insert_contribution(owner: &UserId, contribution: &Contribution) -> SqlStatement {
    SqlStatement::new(
        INSERT_CONTRIBUTION,
        vec![
            contribution.id.to_string().into(),
            contribution.task_id.as_str().into(),
            owner.as_str().into(),
            contribution.content.as_str().into(),
            contribution.created_at.to_rfc3339().into(),
            contribution.updated_at.to_rfc3339().into(),
            contribution.deleted_at.map(Timestamp::to_rfc3339).into(),
        ],
    )
}

/// Returns the statement replacing the stored values of `contribution`.
pub fn update_contribution(contribution: &Contribution) -> SqlStatement {
    SqlStatement::new(
        UPDATE_CONTRIBUTION,
        vec![
            contribution.content.as_str().into(),
            contribution.updated_at.to_rfc3339().into(),
            contribution.deleted_at.map(Timestamp::to_rfc3339).into(),
            contribution.id.to_string().into(),
        ],
    )
}
