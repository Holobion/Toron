use super::{
    loaded_rows::LoadedRows,
    sql_daily_plan::{insert_daily_plan, update_daily_plan, DailyPlanRow, DAILY_PLANS_QUERY},
    DailyPlanRepository,
};
use crate::{
    models::{DailyPlan, UserId},
    storage::StorageError,
    sync::{DatabaseError, LocalDatabase, Snapshot, SqlStatement, WriteQueue, DAILY_PLANS_TABLE},
};

/// A daily plan repository on the local PowerSync database, built like
/// [`super::PowerSyncTaskRepository`].
#[derive(Clone, Debug)]
pub struct PowerSyncDailyPlanRepository {
    owner: UserId,
    snapshot: Snapshot<DailyPlan>,
    writes: WriteQueue,
}

impl PowerSyncDailyPlanRepository {
    /// Builds the repository of `owner`'s daily plans on `snapshot` and `writes`.
    pub fn new(owner: UserId, snapshot: Snapshot<DailyPlan>, writes: WriteQueue) -> Self {
        Self {
            owner,
            snapshot,
            writes,
        }
    }
}

/// Returns the query reading every daily plan, for the watch query that refreshes the snapshot.
pub fn daily_plans_query() -> SqlStatement {
    SqlStatement::new(DAILY_PLANS_QUERY, Vec::new())
}

/// Parses the JSON rows of [`daily_plans_query`], leaving out (and reporting) invalid rows.
///
/// Returns [`DatabaseError::InvalidRows`] when the JSON is not an array of daily plan rows.
pub fn daily_plans_from_json(json: &str) -> Result<LoadedRows<DailyPlan>, DatabaseError> {
    let rows: Vec<DailyPlanRow> =
        serde_json::from_str(json).map_err(|_| DatabaseError::InvalidRows)?;
    Ok(LoadedRows::validate(DAILY_PLANS_TABLE, rows))
}

/// Reads every daily plan from `database`.
///
/// Returns a [`DatabaseError`] when the query fails.
pub async fn load_daily_plans(
    database: &impl LocalDatabase,
) -> Result<LoadedRows<DailyPlan>, DatabaseError> {
    daily_plans_from_json(&database.query_json(&daily_plans_query()).await?)
}

impl DailyPlanRepository for PowerSyncDailyPlanRepository {
    fn list(&self) -> Result<Vec<DailyPlan>, StorageError> {
        Ok(self.snapshot.rows())
    }

    fn save(&mut self, plan: DailyPlan) -> Result<DailyPlan, StorageError> {
        if self.snapshot.contains(|stored| stored.id == plan.id) {
            self.writes.enqueue(vec![update_daily_plan(&plan)])?;
            self.snapshot
                .replace_matching(plan.clone(), |stored| stored.id == plan.id);
        } else {
            self.writes
                .enqueue(vec![insert_daily_plan(&self.owner, &plan)])?;
            self.snapshot.push(plan.clone());
        }
        Ok(plan)
    }
}
