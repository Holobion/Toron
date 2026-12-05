//! `PUT`, `PATCH` and `DELETE /api/contributions/{id}`.

mod body;

use axum::{Json, extract::State, http::StatusCode};

use super::{
    AppState,
    extract::{JsonBody, PathId},
};
use crate::{domain::ContributionId, error::ApiError, services::ServiceError};
pub use body::{ContributionResponse, PatchContributionRequest, PutContributionRequest};

/// Creates or replaces the contribution `id`; answers `200` with the stored contribution.
pub async fn put(
    State(state): State<AppState>,
    PathId(id): PathId<ContributionId>,
    JsonBody(body): JsonBody<PutContributionRequest>,
) -> Result<Json<ContributionResponse>, ApiError> {
    let draft = body.try_into().map_err(ServiceError::Validation)?;
    let contribution = state.contributions.put(id, draft).await?;
    Ok(Json(contribution.into()))
}

/// Replaces the content of the contribution `id`; answers `200` with the stored contribution.
pub async fn patch(
    State(state): State<AppState>,
    PathId(id): PathId<ContributionId>,
    JsonBody(body): JsonBody<PatchContributionRequest>,
) -> Result<Json<ContributionResponse>, ApiError> {
    let (content, updated_at) = body.into_change().map_err(ServiceError::Validation)?;
    let contribution = state.contributions.patch(id, content, updated_at).await?;
    Ok(Json(contribution.into()))
}

/// Soft deletes the contribution `id`; answers `204`.
pub async fn delete(
    State(state): State<AppState>,
    PathId(id): PathId<ContributionId>,
) -> Result<StatusCode, ApiError> {
    state.contributions.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
