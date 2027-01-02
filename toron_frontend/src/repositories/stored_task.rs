use crate::models::{
    SyncStatus, Task, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus, TaskTitle,
    Timestamp,
};
use serde::{Deserialize, Serialize};

/// A stored record that does not hold valid data.
#[derive(Debug, Eq, PartialEq)]
pub struct InvalidRecord;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StoredStatus {
    Backlog,
    Todo,
    Doing,
    Done,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StoredSyncStatus {
    Pending,
    Synced,
    Failed,
}

impl From<TaskStatus> for StoredStatus {
    fn from(status: TaskStatus) -> Self {
        match status {
            TaskStatus::Backlog => Self::Backlog,
            TaskStatus::Todo => Self::Todo,
            TaskStatus::Doing => Self::Doing,
            TaskStatus::Done => Self::Done,
        }
    }
}

impl From<StoredStatus> for TaskStatus {
    fn from(status: StoredStatus) -> Self {
        match status {
            StoredStatus::Backlog => Self::Backlog,
            StoredStatus::Todo => Self::Todo,
            StoredStatus::Doing => Self::Doing,
            StoredStatus::Done => Self::Done,
        }
    }
}

impl From<&SyncStatus> for StoredSyncStatus {
    fn from(status: &SyncStatus) -> Self {
        match status {
            SyncStatus::Pending => Self::Pending,
            SyncStatus::Synced => Self::Synced,
            SyncStatus::Failed => Self::Failed,
        }
    }
}

impl From<StoredSyncStatus> for SyncStatus {
    fn from(status: StoredSyncStatus) -> Self {
        match status {
            StoredSyncStatus::Pending => Self::Pending,
            StoredSyncStatus::Synced => Self::Synced,
            StoredSyncStatus::Failed => Self::Failed,
        }
    }
}

/// The stored (JSON) shape of a [`Task`] in the versions that used the browser storage: plain
/// values, validated again when read back. Tasks had no schedule then.
#[derive(Debug, Deserialize, Serialize)]
pub struct StoredTask {
    id: String,
    title: String,
    description: String,
    status: StoredStatus,
    created_at: u64,
    updated_at: u64,
    deleted_at: Option<u64>,
    sync_status: StoredSyncStatus,
}

impl From<&Task> for StoredTask {
    fn from(task: &Task) -> Self {
        Self {
            id: task.id.as_str().to_owned(),
            title: task.title.as_str().to_owned(),
            description: task.description.as_str().to_owned(),
            status: task.status.into(),
            created_at: task.created_at.as_millis(),
            updated_at: task.updated_at.as_millis(),
            deleted_at: task.deleted_at.map(Timestamp::as_millis),
            sync_status: (&task.sync_status).into(),
        }
    }
}

impl TryFrom<StoredTask> for Task {
    type Error = InvalidRecord;

    /// Rebuilds a [`Task`], applying every domain rule again.
    ///
    /// Returns [`InvalidRecord`] when the id, title or description breaks a rule.
    fn try_from(stored: StoredTask) -> Result<Self, InvalidRecord> {
        Ok(Self {
            id: TaskId::parse(&stored.id).map_err(|_| InvalidRecord)?,
            title: TaskTitle::parse(&stored.title).map_err(|_| InvalidRecord)?,
            description: TaskDescription::parse(&stored.description).map_err(|_| InvalidRecord)?,
            status: stored.status.into(),
            schedule: TaskSchedule::default(),
            priority: TaskPriority::default(),
            abandoned_at: None,
            carried_from: None,
            triaged_at: None,
            to_deepen_since: None,
            created_at: Timestamp::from_millis(stored.created_at),
            updated_at: Timestamp::from_millis(stored.updated_at),
            deleted_at: stored.deleted_at.map(Timestamp::from_millis),
            sync_status: stored.sync_status.into(),
        })
    }
}
