//! `PUT /api/reminders/{id}`.

mod body;

use axum::{Json, extract::State};

use super::{
    AppState,
    auth::AuthenticatedUser,
    extract::{JsonBody, PathId},
};
use crate::{domain::ReminderId, error::ApiError, services::ServiceError};
pub use body::{PutReminderRequest, ReminderResponse};

/// Records that the reminder `id` was shown; answers `200` with it.
pub async fn put(
    State(state): State<AppState>,
    AuthenticatedUser(owner): AuthenticatedUser,
    PathId(id): PathId<ReminderId>,
    JsonBody(body): JsonBody<PutReminderRequest>,
) -> Result<Json<ReminderResponse>, ApiError> {
    let draft = body.into_draft(owner).map_err(ServiceError::Validation)?;
    let reminder = state.reminders.put(owner, id, draft).await?;
    Ok(Json(reminder.into()))
}
