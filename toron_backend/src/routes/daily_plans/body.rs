use serde::{Deserialize, Serialize};

use crate::{
    domain::{DailyPlan, LocalDate, TaskId, Timestamp, UserId},
    routes::fields::{FieldErrors, NullableField, present},
    services::{DailyPlanChanges, DailyPlanDraft, FieldError},
};

/// Body of `PUT /api/daily-plans/{id}`. `owner_id`, when sent, must be the signed-in user; what
/// is not settled yet may be omitted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutDailyPlanRequest {
    owner_id: Option<String>,
    day: Option<String>,
    triaged_at: Option<String>,
    top_task_id: Option<String>,
    completed_at: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

/// Body of `PATCH /api/daily-plans/{id}`: the fields to change, and optionally when they changed.
/// `"top_task_id": null` leaves the day without a most important task.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchDailyPlanRequest {
    triaged_at: Option<String>,
    #[serde(default, deserialize_with = "present")]
    top_task_id: NullableField,
    completed_at: Option<String>,
    updated_at: Option<String>,
}

/// A daily plan as returned by the API.
#[derive(Debug, Serialize)]
pub struct DailyPlanResponse {
    id: String,
    owner_id: String,
    day: String,
    triaged_at: Option<String>,
    top_task_id: Option<String>,
    completed_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl PutDailyPlanRequest {
    /// Validates every field of the body, for a plan of `owner`.
    ///
    /// Returns every invalid field.
    pub fn into_draft(self, owner: UserId) -> Result<DailyPlanDraft, Vec<FieldError>> {
        let mut errors = FieldErrors::default();
        errors.owner(self.owner_id.as_deref(), owner);
        let day = errors.required("day", self.day.as_deref(), LocalDate::parse);
        let triaged_at =
            errors.optional("triaged_at", self.triaged_at.as_deref(), Timestamp::parse);
        let top_task_id =
            errors.optional("top_task_id", self.top_task_id.as_deref(), TaskId::parse);
        let completed_at = errors.optional(
            "completed_at",
            self.completed_at.as_deref(),
            Timestamp::parse,
        );
        let created_at =
            errors.required("created_at", self.created_at.as_deref(), Timestamp::parse);
        let updated_at =
            errors.required("updated_at", self.updated_at.as_deref(), Timestamp::parse);
        let draft = (|| {
            Some(DailyPlanDraft {
                day: day?,
                triaged_at,
                top_task_id,
                completed_at,
                created_at: created_at?,
                updated_at: updated_at?,
            })
        })();
        errors.finish(draft)
    }
}

impl PatchDailyPlanRequest {
    /// Validates the body into the changes and the optional update time.
    ///
    /// Returns every invalid field.
    pub fn into_changes(self) -> Result<(DailyPlanChanges, Option<Timestamp>), Vec<FieldError>> {
        let mut errors = FieldErrors::default();
        let changes = DailyPlanChanges {
            triaged_at: errors.optional("triaged_at", self.triaged_at.as_deref(), Timestamp::parse),
            top_task_id: errors.change("top_task_id", &self.top_task_id, TaskId::parse),
            completed_at: errors.optional(
                "completed_at",
                self.completed_at.as_deref(),
                Timestamp::parse,
            ),
        };
        let updated_at =
            errors.optional("updated_at", self.updated_at.as_deref(), Timestamp::parse);
        errors.finish(Some((changes, updated_at)))
    }
}

impl From<DailyPlan> for DailyPlanResponse {
    fn from(plan: DailyPlan) -> Self {
        Self {
            id: plan.id.to_string(),
            owner_id: plan.owner_id.to_string(),
            day: plan.day.to_string(),
            triaged_at: plan.triaged_at.map(|at| at.to_string()),
            top_task_id: plan.top_task_id.map(|id| id.to_string()),
            completed_at: plan.completed_at.map(|at| at.to_string()),
            created_at: plan.created_at.to_string(),
            updated_at: plan.updated_at.to_string(),
        }
    }
}
