use super::stored_task::{InvalidRecord, StoredSyncStatus};
use crate::{
    models::{
        LocalDate, Task, TaskDescription, TaskId, TaskPriority, TaskSchedule, TaskStatus,
        TaskTitle, Timestamp, UserId,
    },
    sync::{SqlStatement, SqlValue},
};
use serde::Deserialize;

/// Reads every task with its sync status: `failed` when the backend refused or could not take its
/// latest change, `pending` while a change waits in the upload queue (`ps_crud`), `synced` otherwise.
pub const TASKS_QUERY: &str = "SELECT t.id, t.title, t.description, t.status, t.schedule, t.priority, t.abandoned_at, \
     t.carried_from, t.triaged_at, t.to_deepen_since, \
     t.created_at, t.updated_at, t.deleted_at, \
     CASE \
       WHEN EXISTS (SELECT 1 FROM upload_failures f WHERE f.id = t.id) THEN 'failed' \
       WHEN EXISTS (SELECT 1 FROM ps_crud c WHERE json_extract(c.data, '$.id') = t.id) THEN 'pending' \
       ELSE 'synced' \
     END AS sync_status \
     FROM tasks t ORDER BY t.created_at, t.id";

const INSERT_TASK: &str = "INSERT INTO tasks \
     (id, owner_id, title, description, status, schedule, priority, abandoned_at, carried_from, \
     triaged_at, to_deepen_since, created_at, updated_at, deleted_at) \
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

/// `schedule` and `priority` may be `NULL` in a row downloaded before the column existed, which
/// means the default. It stays `NULL` until the user chooses another value: writing the default would
/// upload a change nobody made, and could erase the one made on another device.
const UPDATE_TASK: &str = "UPDATE tasks \
     SET title = ?, description = ?, status = ?, \
     schedule = CASE WHEN schedule IS NULL AND ? = 'whenever' THEN NULL ELSE ? END, \
     priority = CASE WHEN priority IS NULL AND ? = 'p3' THEN NULL ELSE ? END, \
     abandoned_at = ?, carried_from = ?, triaged_at = ?, to_deepen_since = ?, \
     updated_at = ?, deleted_at = ? \
     WHERE id = ?";

/// A row of [`TASKS_QUERY`]: plain values, validated again by [`Task::try_from`]. Synchronized
/// columns may be `NULL` in PowerSync, so every one of them is optional here.
#[derive(Debug, Deserialize)]
pub struct TaskRow {
    id: String,
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    schedule: Option<String>,
    priority: Option<String>,
    abandoned_at: Option<String>,
    carried_from: Option<String>,
    triaged_at: Option<String>,
    to_deepen_since: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    deleted_at: Option<String>,
    sync_status: StoredSyncStatus,
}

impl TryFrom<TaskRow> for Task {
    type Error = InvalidRecord;

    /// Rebuilds a [`Task`], applying every domain rule again.
    ///
    /// Returns [`InvalidRecord`] when a value is missing or breaks a rule.
    fn try_from(row: TaskRow) -> Result<Self, InvalidRecord> {
        let timestamp = |raw: Option<String>| {
            raw.as_deref()
                .map(Timestamp::parse_rfc3339)
                .transpose()
                .map_err(|_| InvalidRecord)
        };
        Ok(Self {
            id: TaskId::parse(&row.id).map_err(|_| InvalidRecord)?,
            title: TaskTitle::parse(&row.title.ok_or(InvalidRecord)?).map_err(|_| InvalidRecord)?,
            description: TaskDescription::parse(row.description.as_deref().unwrap_or_default())
                .map_err(|_| InvalidRecord)?,
            status: row
                .status
                .as_deref()
                .and_then(TaskStatus::from_name)
                .ok_or(InvalidRecord)?,
            schedule: row
                .schedule
                .as_deref()
                .map_or(Ok(TaskSchedule::default()), TaskSchedule::parse)
                .map_err(|_| InvalidRecord)?,
            priority: row
                .priority
                .as_deref()
                .map_or(Some(TaskPriority::default()), TaskPriority::from_name)
                .ok_or(InvalidRecord)?,
            abandoned_at: timestamp(row.abandoned_at)?,
            carried_from: row
                .carried_from
                .as_deref()
                .map(LocalDate::parse)
                .transpose()
                .map_err(|_| InvalidRecord)?,
            triaged_at: timestamp(row.triaged_at)?,
            to_deepen_since: timestamp(row.to_deepen_since)?,
            created_at: timestamp(row.created_at)?.ok_or(InvalidRecord)?,
            updated_at: timestamp(row.updated_at)?.ok_or(InvalidRecord)?,
            deleted_at: timestamp(row.deleted_at)?,
            sync_status: row.sync_status.into(),
        })
    }
}

/// Returns the statement storing the new `task` of `owner`.
pub fn insert_task(owner: &UserId, task: &Task) -> SqlStatement {
    SqlStatement::new(
        INSERT_TASK,
        vec![
            task.id.as_str().into(),
            owner.as_str().into(),
            task.title.as_str().into(),
            task.description.as_str().into(),
            task.status.as_str().into(),
            task.schedule.to_string().into(),
            task.priority.as_str().into(),
            task.abandoned_at.map(Timestamp::to_rfc3339).into(),
            task.carried_from.map(|day| day.to_string()).into(),
            task.triaged_at.map(Timestamp::to_rfc3339).into(),
            task.to_deepen_since.map(Timestamp::to_rfc3339).into(),
            task.created_at.to_rfc3339().into(),
            task.updated_at.to_rfc3339().into(),
            task.deleted_at.map(Timestamp::to_rfc3339).into(),
        ],
    )
}

/// Returns the statement replacing the stored values of `task`.
pub fn update_task(task: &Task) -> SqlStatement {
    SqlStatement::new(
        UPDATE_TASK,
        vec![
            task.title.as_str().into(),
            task.description.as_str().into(),
            task.status.as_str().into(),
            task.schedule.to_string().into(),
            task.schedule.to_string().into(),
            task.priority.as_str().into(),
            task.priority.as_str().into(),
            task.abandoned_at.map(Timestamp::to_rfc3339).into(),
            task.carried_from.map(|day| day.to_string()).into(),
            task.triaged_at.map(Timestamp::to_rfc3339).into(),
            task.to_deepen_since.map(Timestamp::to_rfc3339).into(),
            task.updated_at.to_rfc3339().into(),
            SqlValue::from(task.deleted_at.map(Timestamp::to_rfc3339)),
            task.id.as_str().into(),
        ],
    )
}
