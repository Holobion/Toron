use chrono::{DateTime, NaiveDate, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    domain::{
        Contribution, ContributionContent, ContributionId, DailyPlan, DailyPlanId, LocalDate, Task,
        TaskDescription, TaskId, TaskTitle, Timestamp, UserId,
    },
    repositories::RepositoryError,
};

/// A `tasks` row as read from PostgreSQL (`status` and `priority` cast to text), before validation.
#[derive(Debug, FromRow)]
pub struct TaskRow {
    id: Uuid,
    owner_id: Uuid,
    title: String,
    description: String,
    status: String,
    schedule: String,
    priority: String,
    abandoned_at: Option<DateTime<Utc>>,
    carried_from: Option<NaiveDate>,
    triaged_at: Option<DateTime<Utc>>,
    to_deepen_since: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

/// A `contributions` row as read from PostgreSQL, before validation.
#[derive(Debug, FromRow)]
pub struct ContributionRow {
    id: Uuid,
    task_id: Uuid,
    owner_id: Uuid,
    content: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

/// A `daily_plans` row as read from PostgreSQL, before validation.
#[derive(Debug, FromRow)]
pub struct DailyPlanRow {
    id: Uuid,
    owner_id: Uuid,
    day: NaiveDate,
    top_task_id: Option<Uuid>,
    completed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

fn corrupt(table: &'static str, id: Uuid) -> impl Fn(&dyn std::fmt::Display) -> RepositoryError {
    move |reason| RepositoryError::CorruptRow {
        table,
        id: id.to_string(),
        reason: reason.to_string(),
    }
}

impl TryFrom<TaskRow> for Task {
    type Error = RepositoryError;

    /// Validates a stored row into a [`Task`].
    fn try_from(row: TaskRow) -> Result<Self, Self::Error> {
        let corrupt = corrupt("tasks", row.id);
        Ok(Self {
            id: TaskId::from_uuid(row.id).map_err(|e| corrupt(&e))?,
            owner_id: UserId::from_uuid(row.owner_id).map_err(|e| corrupt(&e))?,
            title: TaskTitle::parse(&row.title).map_err(|e| corrupt(&e))?,
            description: TaskDescription::parse(&row.description).map_err(|e| corrupt(&e))?,
            status: row.status.parse().map_err(|e| corrupt(&e))?,
            schedule: row.schedule.parse().map_err(|e| corrupt(&e))?,
            priority: row.priority.parse().map_err(|e| corrupt(&e))?,
            abandoned_at: row.abandoned_at.map(Timestamp::from_datetime),
            carried_from: row
                .carried_from
                .map(LocalDate::from_date)
                .transpose()
                .map_err(|e| corrupt(&e))?,
            triaged_at: row.triaged_at.map(Timestamp::from_datetime),
            to_deepen_since: row.to_deepen_since.map(Timestamp::from_datetime),
            created_at: Timestamp::from_datetime(row.created_at),
            updated_at: Timestamp::from_datetime(row.updated_at),
            deleted_at: row.deleted_at.map(Timestamp::from_datetime),
        })
    }
}

impl TryFrom<ContributionRow> for Contribution {
    type Error = RepositoryError;

    /// Validates a stored row into a [`Contribution`].
    fn try_from(row: ContributionRow) -> Result<Self, Self::Error> {
        let corrupt = corrupt("contributions", row.id);
        Ok(Self {
            id: ContributionId::from_uuid(row.id).map_err(|e| corrupt(&e))?,
            task_id: TaskId::from_uuid(row.task_id).map_err(|e| corrupt(&e))?,
            owner_id: UserId::from_uuid(row.owner_id).map_err(|e| corrupt(&e))?,
            content: ContributionContent::parse(&row.content).map_err(|e| corrupt(&e))?,
            created_at: Timestamp::from_datetime(row.created_at),
            updated_at: Timestamp::from_datetime(row.updated_at),
            deleted_at: row.deleted_at.map(Timestamp::from_datetime),
        })
    }
}

impl TryFrom<DailyPlanRow> for DailyPlan {
    type Error = RepositoryError;

    /// Validates a stored row into a [`DailyPlan`].
    fn try_from(row: DailyPlanRow) -> Result<Self, Self::Error> {
        let corrupt = corrupt("daily_plans", row.id);
        Ok(Self {
            id: DailyPlanId::from_uuid(row.id).map_err(|e| corrupt(&e))?,
            owner_id: UserId::from_uuid(row.owner_id).map_err(|e| corrupt(&e))?,
            day: LocalDate::from_date(row.day).map_err(|e| corrupt(&e))?,
            top_task_id: row
                .top_task_id
                .map(TaskId::from_uuid)
                .transpose()
                .map_err(|e| corrupt(&e))?,
            completed_at: row.completed_at.map(Timestamp::from_datetime),
            created_at: Timestamp::from_datetime(row.created_at),
            updated_at: Timestamp::from_datetime(row.updated_at),
        })
    }
}
