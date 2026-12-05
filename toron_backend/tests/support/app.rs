use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use toron_backend::{
    repositories::memory::MemoryStore,
    routes::{self, AppState},
    services::FixedClock,
};
use tower::ServiceExt;

use super::fixtures::{NOW, at};

/// Router on an in-memory store and a fixed clock.
pub fn memory_app() -> Router {
    let clock = Arc::new(FixedClock(at(NOW)));
    routes::router(AppState::memory(Arc::new(MemoryStore::default()), clock))
}

/// Router on PostgreSQL and a fixed clock.
pub fn postgres_app(pool: PgPool) -> Router {
    routes::router(AppState::postgres(pool, Arc::new(FixedClock(at(NOW)))))
}

/// Sends a request with an optional JSON body and returns the status and JSON body
/// (`Value::Null` when the body is empty).
pub async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("json body")
    };
    (status, json)
}
