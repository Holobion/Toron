//! `PUT` and `PATCH /api/daily-plans/{id}`.

mod body;

use axum::{Json, extract::State};

use super::{
    AppState,
    auth::AuthenticatedUser,
    extract::{JsonBody, PathId},
};
use crate::{domain::DailyPlanId, error::ApiError, services::ServiceError};
pub use body::{DailyPlanResponse, PatchDailyPlanRequest, PutDailyPlanRequest};

/// Creates the daily plan `id`, or merges the body into it; answers `200` with the stored plan.
pub async fn put(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<DailyPlanId>,
    JsonBody(body): JsonBody<PutDailyPlanRequest>,
) -> Result<Json<DailyPlanResponse>, ApiError> {
    let draft = body.into_draft(owner).map_err(ServiceError::Validation)?;
    let plan = state.daily_plans.put(owner, id, draft).await?;
    Ok(Json(plan.into()))
}

/// Changes some fields of the daily plan `id`; answers `200` with the stored plan.
pub async fn patch(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<DailyPlanId>,
    JsonBody(body): JsonBody<PatchDailyPlanRequest>,
) -> Result<Json<DailyPlanResponse>, ApiError> {
    let (changes, updated_at) = body.into_changes().map_err(ServiceError::Validation)?;
    let plan = state
        .daily_plans
        .patch(owner, id, changes, updated_at)
        .await?;
    Ok(Json(plan.into()))
}
