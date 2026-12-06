//! The write API refuses requests without a valid access token: missing, malformed, expired,
//! signed by another key, or issued for another audience.

mod support;

use std::sync::Arc;

use axum::http::{Method, StatusCode, header};
use serde_json::Value;
use support::{
    app::{json_request, memory_app, memory_app_with_key, send_as, send_request, token_key},
    auth_scenarios::signed_up_user,
    fixtures::{at, new_task_id},
    scenarios::task_body,
};
use toron_backend::{
    auth::{TokenIssuer, TokenKey},
    config::{AccessTokenTtl, TokenAudience},
    domain::UserId,
};

/// A token for `user` signed by `key`, issued at `issued_at` for `audience`.
fn token(key: Arc<TokenKey>, audience: &str, user: &str, issued_at: &str) -> String {
    TokenIssuer::new(
        key,
        TokenAudience::parse(audience).expect("audience"),
        AccessTokenTtl::DEFAULT,
    )
    .issue(UserId::parse(user).expect("user"), at(issued_at))
    .expect("token")
    .expose()
    .to_owned()
}

fn task_uri() -> String {
    format!("/api/tasks/{}", new_task_id())
}

#[tokio::test]
async fn every_write_endpoint_requires_a_token() {
    let app = memory_app();
    let requests = [
        (Method::PUT, task_uri(), Some(task_body("Write"))),
        (
            Method::PATCH,
            task_uri(),
            Some(serde_json::json!({ "title": "x" })),
        ),
        (Method::DELETE, task_uri(), None),
        (
            Method::PUT,
            "/api/contributions/6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11".into(),
            None,
        ),
        (
            Method::PATCH,
            "/api/contributions/6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11".into(),
            None,
        ),
        (
            Method::DELETE,
            "/api/contributions/6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11".into(),
            None,
        ),
    ];

    for (method, uri, body) in requests {
        let (status, headers, body) =
            send_request(&app, json_request(method.clone(), &uri, body)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert_eq!(body["error"], "unauthorized");
        assert_eq!(headers[header::WWW_AUTHENTICATE], "Bearer");
    }
}

#[tokio::test]
async fn a_token_in_another_scheme_counts_as_missing() {
    let mut request = json_request(Method::DELETE, &task_uri(), None);
    request.headers_mut().insert(
        header::AUTHORIZATION,
        "Basic dXNlcjpwYXNz".parse().expect("header"),
    );

    let (status, headers, _) = send_request(&memory_app(), request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(headers[header::WWW_AUTHENTICATE], "Bearer");
}

async fn assert_rejected(app: &axum::Router, token: &str, reason: &str) {
    let (status, body) = send_as(app, token, Method::DELETE, &task_uri(), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{reason}");
    assert_eq!(body["error"], "unauthorized", "{reason}");
    assert_eq!(body["message"], Value::from(reason));
}

#[tokio::test]
async fn rejects_malformed_tokens() {
    let app = memory_app();
    for garbage in ["abc", "a.b.c", "eyJhbGciOiJub25lIn0.eyJzdWIiOiJ4In0."] {
        assert_rejected(&app, garbage, "the token is malformed").await;
    }
}

#[tokio::test]
async fn rejects_an_expired_token() {
    let key = token_key();
    let app = memory_app_with_key(key.clone());
    let user = "0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21";

    let expired = token(key, "toron", user, "2026-02-01T07:45:00Z");

    assert_rejected(&app, &expired, "the token has expired").await;
}

#[tokio::test]
async fn rejects_a_token_signed_by_another_key() {
    let app = memory_app();
    let user = "0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21";

    let foreign = token(token_key(), "toron", user, "2026-02-01T07:59:00Z");

    assert_rejected(&app, &foreign, "the token was signed by an unknown key").await;
}

#[tokio::test]
async fn rejects_a_forged_signature_under_our_key_id() {
    let key = token_key();
    let app = memory_app_with_key(key.clone());
    let genuine = signed_up_user(&app).await.token;
    let (unsigned, _) = genuine.rsplit_once('.').expect("three parts");
    let forged = format!("{unsigned}.{}", "A".repeat(86));

    assert_rejected(&app, &forged, "the token signature is invalid").await;
}

#[tokio::test]
async fn rejects_a_token_for_another_audience() {
    let key = token_key();
    let app = memory_app_with_key(key.clone());
    let user = "0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21";

    let elsewhere = token(key, "another-service", user, "2026-02-01T07:59:00Z");

    assert_rejected(&app, &elsewhere, "the token is for another audience").await;
}

#[tokio::test]
async fn accepts_a_valid_token() {
    let app = memory_app();
    let user = signed_up_user(&app).await;

    let (status, _) = send_as(
        &app,
        &user.token,
        Method::PUT,
        &task_uri(),
        Some(task_body("Write")),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
}
