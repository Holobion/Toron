//! `PUT`, `PATCH` and `DELETE /api/tasks/{id}`.

mod body;

use axum::{Json, extract::State, http::StatusCode};

use super::{
    AppState,
    extract::{JsonBody, PathId},
};
use crate::{domain::TaskId, error::ApiError, services::ServiceError};
pub use body::{PatchTaskRequest, PutTaskRequest, TaskResponse};

/// Creates or replaces the task `id`; answers `200` with the stored task.
pub async fn put(
    State(state): State<AppState>,
    PathId(id): PathId<TaskId>,
    JsonBody(body): JsonBody<PutTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let draft = body.try_into().map_err(ServiceError::Validation)?;
    let task = state.tasks.put(id, draft).await?;
    Ok(Json(task.into()))
}

/// Changes some fields of the task `id`; answers `200` with the stored task.
pub async fn patch(
    State(state): State<AppState>,
    PathId(id): PathId<TaskId>,
    JsonBody(body): JsonBody<PatchTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let (changes, updated_at) = body.into_changes().map_err(ServiceError::Validation)?;
    let task = state.tasks.patch(id, changes, updated_at).await?;
    Ok(Json(task.into()))
}

/// Soft deletes the task `id` and its contributions; answers `204`.
pub async fn delete(
    State(state): State<AppState>,
    PathId(id): PathId<TaskId>,
) -> Result<StatusCode, ApiError> {
    state.tasks.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
