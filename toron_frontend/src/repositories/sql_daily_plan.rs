use super::stored_task::InvalidRecord;
use crate::{
    models::{DailyPlan, DailyPlanId, LocalDate, TaskId, Timestamp, UserId},
    sync::SqlStatement,
};
use serde::Deserialize;

/// Reads every daily plan, earliest day first.
pub const DAILY_PLANS_QUERY: &str =
    "SELECT id, day, triaged_at, top_task_id, completed_at, created_at, updated_at \
     FROM daily_plans ORDER BY day, id";

const INSERT_DAILY_PLAN: &str = "INSERT INTO daily_plans \
     (id, owner_id, day, triaged_at, top_task_id, completed_at, created_at, updated_at) \
     SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8 \
     WHERE NOT EXISTS (SELECT 1 FROM daily_plans WHERE id = ?1)";

/// Writes nothing when the row already holds these decisions: the backend refuses a change of
/// `updated_at` alone.
const COMPLETE_DAILY_PLAN: &str = "UPDATE daily_plans \
     SET triaged_at = COALESCE(?2, triaged_at), top_task_id = COALESCE(?3, top_task_id), \
     completed_at = COALESCE(?4, completed_at), updated_at = ?5 \
     WHERE id = ?1 AND (COALESCE(?2, triaged_at) IS NOT triaged_at \
     OR COALESCE(?3, top_task_id) IS NOT top_task_id \
     OR COALESCE(?4, completed_at) IS NOT completed_at)";

const UPDATE_DAILY_PLAN: &str = "UPDATE daily_plans \
     SET triaged_at = ?, top_task_id = ?, completed_at = ?, updated_at = ? WHERE id = ?";

/// A row of [`DAILY_PLANS_QUERY`], validated again by [`DailyPlan::try_from`].
#[derive(Debug, Deserialize)]
pub struct DailyPlanRow {
    id: String,
    day: Option<String>,
    triaged_at: Option<String>,
    top_task_id: Option<String>,
    completed_at: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

impl TryFrom<DailyPlanRow> for DailyPlan {
    type Error = InvalidRecord;

    /// Rebuilds a [`DailyPlan`], applying every domain rule again.
    ///
    /// Returns [`InvalidRecord`] when a value is missing or breaks a rule.
    fn try_from(row: DailyPlanRow) -> Result<Self, InvalidRecord> {
        let timestamp = |raw: Option<String>| {
            raw.as_deref()
                .map(Timestamp::parse_rfc3339)
                .transpose()
                .map_err(|_| InvalidRecord)
        };
        Ok(Self {
            id: DailyPlanId::parse(&row.id).map_err(|_| InvalidRecord)?,
            day: LocalDate::parse(&row.day.ok_or(InvalidRecord)?).map_err(|_| InvalidRecord)?,
            triaged_at: timestamp(row.triaged_at)?,
            top_task_id: row
                .top_task_id
                .as_deref()
                .map(TaskId::parse)
                .transpose()
                .map_err(|_| InvalidRecord)?,
            completed_at: timestamp(row.completed_at)?,
            created_at: timestamp(row.created_at)?.ok_or(InvalidRecord)?,
            updated_at: timestamp(row.updated_at)?.ok_or(InvalidRecord)?,
        })
    }
}

/// Returns the statements storing the new `plan` of `owner`. When another device's plan of that day
/// was downloaded meanwhile, they add what `plan` settles to it. The tables of PowerSync are views,
/// which do not accept `ON CONFLICT`.
pub fn create_daily_plan(owner: &UserId, plan: &DailyPlan) -> Vec<SqlStatement> {
    vec![insert_daily_plan(owner, plan), complete_daily_plan(plan)]
}

fn complete_daily_plan(plan: &DailyPlan) -> SqlStatement {
    SqlStatement::new(
        COMPLETE_DAILY_PLAN,
        vec![
            plan.id.to_string().into(),
            plan.triaged_at.map(Timestamp::to_rfc3339).into(),
            plan.top_task_id.as_ref().map(ToString::to_string).into(),
            plan.completed_at.map(Timestamp::to_rfc3339).into(),
            plan.updated_at.to_rfc3339().into(),
        ],
    )
}

fn insert_daily_plan(owner: &UserId, plan: &DailyPlan) -> SqlStatement {
    SqlStatement::new(
        INSERT_DAILY_PLAN,
        vec![
            plan.id.to_string().into(),
            owner.as_str().into(),
            plan.day.to_string().into(),
            plan.triaged_at.map(Timestamp::to_rfc3339).into(),
            plan.top_task_id.as_ref().map(ToString::to_string).into(),
            plan.completed_at.map(Timestamp::to_rfc3339).into(),
            plan.created_at.to_rfc3339().into(),
            plan.updated_at.to_rfc3339().into(),
        ],
    )
}

/// Returns the statement replacing what is settled in the stored `plan`.
pub fn update_daily_plan(plan: &DailyPlan) -> SqlStatement {
    SqlStatement::new(
        UPDATE_DAILY_PLAN,
        vec![
            plan.triaged_at.map(Timestamp::to_rfc3339).into(),
            plan.top_task_id.as_ref().map(ToString::to_string).into(),
            plan.completed_at.map(Timestamp::to_rfc3339).into(),
            plan.updated_at.to_rfc3339().into(),
            plan.id.to_string().into(),
        ],
    )
}
