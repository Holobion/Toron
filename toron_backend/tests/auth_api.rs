//! `POST /api/auth/register` and `POST /api/auth/login` on the in-memory store: success paths,
//! validation, enumeration resistance and rate limiting.

mod support;

use axum::http::{Method, StatusCode, header};
use serde_json::json;
use support::{
    app::{json_request, memory_app, memory_app_with_auth, send, send_request, token_key},
    auth_scenarios::{self, PASSWORD, login, new_email, register},
};
use toron_backend::{config::AuthRateLimit, routes::AuthSetup, services::FAILED_SIGN_IN_LIMIT};

#[tokio::test]
async fn sign_up_then_sign_in() {
    auth_scenarios::sign_up_then_sign_in(&memory_app()).await;
}

#[tokio::test]
async fn sign_up_does_not_reveal_a_known_address() {
    auth_scenarios::sign_up_does_not_reveal_a_known_address(&memory_app()).await;
}

#[tokio::test]
async fn sign_in_does_not_reveal_a_known_address() {
    auth_scenarios::sign_in_does_not_reveal_a_known_address(&memory_app()).await;
}

#[tokio::test]
async fn sign_up_validates_every_field() {
    let (status, body) = send(
        &memory_app(),
        Method::POST,
        "/api/auth/register",
        Some(json!({ "email": "not an address", "password": "short" })),
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["fields"],
        json!([
            { "field": "email", "message": "must be a valid email address" },
            { "field": "password", "message": "must be at least 12 characters" },
        ])
    );
}

#[tokio::test]
async fn sign_in_requires_both_fields_and_rejects_unknown_ones() {
    let app = memory_app();
    let (status, body) = send(&app, Method::POST, "/api/auth/login", Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "email");
    assert_eq!(body["fields"][1]["field"], "password");

    let extra = json!({ "email": new_email(), "password": PASSWORD, "admin": true });
    let (status, _) = send(&app, Method::POST, "/api/auth/login", Some(extra)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_sign_in_password_shorter_than_the_sign_up_rule_is_checked_not_rejected() {
    let (status, _) = login(&memory_app(), &new_email(), "short").await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn limits_auth_requests_per_client_address() {
    let mut auth = AuthSetup::for_tests(token_key()).expect("auth setup");
    auth.settings.rate_limit = AuthRateLimit::parse("2").expect("limit");
    let app = memory_app_with_auth(auth);
    let email = new_email();

    assert_eq!(register(&app, &email, PASSWORD).await, StatusCode::ACCEPTED);
    assert_eq!(login(&app, &email, PASSWORD).await.0, StatusCode::OK);
    let (status, headers, body) = send_request(
        &app,
        json_request(
            Method::POST,
            "/api/auth/login",
            Some(json!({ "email": email, "password": PASSWORD })),
        ),
    )
    .await;

    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"], "too_many_requests");
    let retry: u64 = headers[header::RETRY_AFTER]
        .to_str()
        .expect("text")
        .parse()
        .expect("seconds");
    assert!((1..=60).contains(&retry));
    let (status, _) = send(&app, Method::GET, "/api/health", None).await;
    assert_eq!(status, StatusCode::OK, "other endpoints are not limited");
}

#[tokio::test]
async fn trusted_proxy_headers_separate_clients() {
    let mut auth = AuthSetup::for_tests(token_key()).expect("auth setup");
    auth.settings.rate_limit = AuthRateLimit::parse("1").expect("limit");
    auth.settings.trust_proxy_headers = true;
    let app = memory_app_with_auth(auth);
    let from = |ip: &str| {
        let mut request = json_request(
            Method::POST,
            "/api/auth/login",
            Some(json!({ "email": new_email(), "password": PASSWORD })),
        );
        request
            .headers_mut()
            .insert("x-real-ip", ip.parse().expect("header"));
        request
    };

    assert_eq!(
        send_request(&app, from("203.0.113.1")).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_request(&app, from("203.0.113.2")).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_request(&app, from("203.0.113.1")).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn locks_an_address_after_repeated_failed_sign_ins() {
    let app = memory_app();
    let email = new_email();
    register(&app, &email, PASSWORD).await;

    for _ in 0..FAILED_SIGN_IN_LIMIT {
        assert_eq!(
            login(&app, &email, "wrong password").await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    let (status, body) = login(&app, &email, PASSWORD).await;
    assert_eq!(
        status,
        StatusCode::TOO_MANY_REQUESTS,
        "even the right password"
    );
    assert_eq!(body["error"], "too_many_requests");
    assert_eq!(
        login(&app, &new_email(), PASSWORD).await.0,
        StatusCode::UNAUTHORIZED,
        "other addresses are not locked"
    );
}
