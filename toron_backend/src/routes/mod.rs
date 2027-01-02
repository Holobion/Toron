//! Axum handlers and the HTTP router.

pub mod auth;
mod contributions;
mod daily_plans;
mod extract;
mod fields;
mod health;
mod jwks;
mod reminders;
mod state;
mod tasks;

use axum::{
    Router, middleware,
    routing::{get, post, put},
};
use tower_http::trace::TraceLayer;

pub use health::{DatabaseStatus, HealthResponse, HealthStatus};
pub use state::{AppState, AuthSetup};

/// Prefix of every API route; Nginx forwards `/api/` to the backend unchanged.
pub const API_PREFIX: &str = "/api";

/// Path of the public key set, read by PowerSync (`JWKS_URI`).
pub const JWKS_PATH: &str = "/.well-known/jwks.json";

/// Builds the application router on `state`, with request tracing.
pub fn router(state: AppState) -> Router {
    let auth = Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/refresh", post(auth::refresh))
        .route("/logout", post(auth::logout))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::rate_limit,
        ));
    let api = Router::new()
        .nest("/auth", auth)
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
        )
        .route(
            "/daily-plans/{id}",
            put(daily_plans::put).patch(daily_plans::patch),
        )
        .route("/reminders/{id}", put(reminders::put));
    Router::new()
        .nest(API_PREFIX, api)
        .route(JWKS_PATH, get(jwks::jwks))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
