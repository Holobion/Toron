//! Axum handlers and the HTTP router.

mod contributions;
mod extract;
mod fields;
mod health;
mod state;
mod tasks;

use axum::{Router, routing::get, routing::put};
use tower_http::trace::TraceLayer;

pub use health::{DatabaseStatus, HealthResponse, HealthStatus};
pub use state::AppState;

/// Prefix of every API route; Nginx forwards `/api/` to the backend unchanged.
pub const API_PREFIX: &str = "/api";

/// Builds the application router on `state`, with request tracing.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health))
        .route(
            "/tasks/{id}",
            put(tasks::put).patch(tasks::patch).delete(tasks::delete),
        )
        .route(
            "/contributions/{id}",
            put(contributions::put)
                .patch(contributions::patch)
                .delete(contributions::delete),
        );
    Router::new()
        .nest(API_PREFIX, api)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
