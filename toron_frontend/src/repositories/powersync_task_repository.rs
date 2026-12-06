use super::{
    loaded_rows::LoadedRows,
    sql_task::{insert_task, update_task, TaskRow, TASKS_QUERY},
    TaskRepository, TaskRepositoryError,
};
use crate::{
    models::{Task, UserId},
    sync::{DatabaseError, LocalDatabase, Snapshot, SqlStatement, WriteQueue, TASKS_TABLE},
};

/// A task repository on the local PowerSync database.
///
/// Reads come from a [`Snapshot`] of the `tasks` table, kept up to date by a watch query; writes
/// change the snapshot right away and queue the matching SQL, applied in order by the write
/// queue. PowerSync then records each change in its upload queue.
#[derive(Clone, Debug)]
pub struct PowerSyncTaskRepository {
    owner: UserId,
    snapshot: Snapshot<Task>,
    writes: WriteQueue,
}

impl PowerSyncTaskRepository {
    /// Builds the repository of `owner`'s tasks on `snapshot` and `writes`.
    pub fn new(owner: UserId, snapshot: Snapshot<Task>, writes: WriteQueue) -> Self {
        Self {
            owner,
            snapshot,
            writes,
        }
    }
}

/// Returns the query reading every task, for the watch query that refreshes the snapshot.
pub fn tasks_query() -> SqlStatement {
    SqlStatement::new(TASKS_QUERY, Vec::new())
}

/// Parses the JSON rows of [`tasks_query`] into tasks, leaving out (and reporting) invalid rows.
///
/// Returns [`DatabaseError::InvalidRows`] when the JSON is not an array of task rows.
pub fn tasks_from_json(json: &str) -> Result<LoadedRows<Task>, DatabaseError> {
    let rows: Vec<TaskRow> = serde_json::from_str(json).map_err(|_| DatabaseError::InvalidRows)?;
    Ok(LoadedRows::validate(TASKS_TABLE, rows))
}

/// Reads every task from `database`.
///
/// Returns a [`DatabaseError`] when the query fails.
pub async fn load_tasks(database: &impl LocalDatabase) -> Result<LoadedRows<Task>, DatabaseError> {
    tasks_from_json(&database.query_json(&tasks_query()).await?)
}

impl TaskRepository for PowerSyncTaskRepository {
    fn list(&self) -> Result<Vec<Task>, TaskRepositoryError> {
        Ok(self.snapshot.rows())
    }

    fn insert(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        self.writes.enqueue(vec![insert_task(&self.owner, &task)])?;
        self.snapshot.push(task.clone());
        Ok(task)
    }

    fn update(&mut self, task: Task) -> Result<Task, TaskRepositoryError> {
        if !self.snapshot.contains(|stored| stored.id == task.id) {
            return Err(TaskRepositoryError::NotFound(task.id));
        }
        self.writes.enqueue(vec![update_task(&task)])?;
        self.snapshot
            .replace_matching(task.clone(), |stored| stored.id == task.id);
        Ok(task)
    }
}
