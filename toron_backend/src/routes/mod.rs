//! Axum handlers and the HTTP router.

mod health;

use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

pub use health::{HealthResponse, HealthStatus};

/// Prefix of every API route; Nginx forwards `/api/` to the backend unchanged.
pub const API_PREFIX: &str = "/api";

/// Builds the application router with request tracing.
pub fn router() -> Router {
    let api = Router::new().route("/health", get(health::health));
    Router::new()
        .nest(API_PREFIX, api)
        .layer(TraceLayer::new_for_http())
}
