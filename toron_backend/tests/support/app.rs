use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use toron_backend::{
    auth::TokenKey,
    repositories::memory::MemoryStore,
    routes::{self, AppState, AuthSetup},
    services::FixedClock,
};
use tower::ServiceExt;

use super::fixtures::{NOW, at};

/// A new random token signing key.
pub fn token_key() -> Arc<TokenKey> {
    Arc::new(TokenKey::generate().expect("token key"))
}

/// Router on an in-memory store, a fixed clock and a new signing key.
pub fn memory_app() -> Router {
    memory_app_with_key(token_key())
}

/// Router on an in-memory store and a fixed clock, signing with `key`.
pub fn memory_app_with_key(key: Arc<TokenKey>) -> Router {
    memory_app_with_auth(AuthSetup::for_tests(key).expect("auth setup"))
}

/// Router on an in-memory store and a fixed clock, with `auth`.
pub fn memory_app_with_auth(auth: AuthSetup) -> Router {
    let clock = Arc::new(FixedClock(at(NOW)));
    routes::router(AppState::memory(
        Arc::new(MemoryStore::default()),
        clock,
        auth,
    ))
}

/// Router on PostgreSQL, a fixed clock and a new signing key.
pub fn postgres_app(pool: PgPool) -> Router {
    routes::router(AppState::postgres(
        pool,
        Arc::new(FixedClock(at(NOW))),
        AuthSetup::for_tests(token_key()).expect("auth setup"),
    ))
}

/// Sends a request with an optional JSON body and returns the status and JSON body
/// (`Value::Null` when the body is empty).
pub async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, _, json) = send_request(app, json_request(method, uri, body)).await;
    (status, json)
}

/// Sends a request authenticated with the bearer `token`, with an optional JSON body, and
/// returns the status and JSON body (`Value::Null` when the body is empty).
pub async fn send_as(
    app: &Router,
    token: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = json_request(method, uri, body);
    request.headers_mut().insert(
        header::AUTHORIZATION,
        format!("Bearer {token}").parse().expect("header"),
    );
    let (status, _, json) = send_request(app, request).await;
    (status, json)
}

/// Builds a request with an optional JSON body.
pub fn json_request(method: Method, uri: &str, body: Option<Value>) -> Request<Body> {
    let request = Request::builder().method(method).uri(uri);
    match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .expect("request")
}

/// Sends `request` and returns the status, the headers and the JSON body
/// (`Value::Null` when the body is empty).
pub async fn send_request(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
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
    (status, headers, json)
}
