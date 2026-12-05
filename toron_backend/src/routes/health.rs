use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;

use super::AppState;

/// Overall state reported by the health endpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Ok,
    Unavailable,
}

/// Whether the database answers.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseStatus {
    Up,
    Down,
}

/// Body of `GET /api/health`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub version: &'static str,
    pub database: DatabaseStatus,
}

/// Handles `GET /api/health`: `200` when the server and its database answer, `503` otherwise,
/// with the running version in both cases.
pub async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let (code, status, database) = match state.database.ping().await {
        Ok(()) => (StatusCode::OK, HealthStatus::Ok, DatabaseStatus::Up),
        Err(error) => {
            tracing::warn!(%error, "database health check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                HealthStatus::Unavailable,
                DatabaseStatus::Down,
            )
        }
    };
    let body = HealthResponse {
        status,
        version: env!("CARGO_PKG_VERSION"),
        database,
    };
    (code, Json(body))
}
