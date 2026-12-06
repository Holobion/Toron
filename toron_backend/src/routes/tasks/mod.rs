//! `PUT`, `PATCH` and `DELETE /api/tasks/{id}`.

mod body;

use axum::{Json, extract::State, http::StatusCode};

use super::{
    AppState,
    auth::AuthenticatedUser,
    extract::{JsonBody, PathId},
};
use crate::{domain::TaskId, error::ApiError, services::ServiceError};
pub use body::{PatchTaskRequest, PutTaskRequest, TaskResponse};

/// Creates or replaces the task `id`; answers `200` with the stored task.
pub async fn put(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<TaskId>,
    JsonBody(body): JsonBody<PutTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let draft = body.into_draft(owner).map_err(ServiceError::Validation)?;
    let task = state.tasks.put(owner, id, draft).await?;
    Ok(Json(task.into()))
}

/// Changes some fields of the task `id`; answers `200` with the stored task.
pub async fn patch(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<TaskId>,
    JsonBody(body): JsonBody<PatchTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let (changes, updated_at) = body.into_changes().map_err(ServiceError::Validation)?;
    let task = state.tasks.patch(owner, id, changes, updated_at).await?;
    Ok(Json(task.into()))
}

/// Soft deletes the task `id` and its contributions; answers `204`.
pub async fn delete(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<TaskId>,
) -> Result<StatusCode, ApiError> {
    state.tasks.delete(owner, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
