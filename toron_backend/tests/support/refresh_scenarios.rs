//! Refresh and sign-out scenarios, run against the in-memory store and against PostgreSQL.
//! The apps use a fixed clock, so a reused token is always inside the reuse grace window here;
//! the time-dependent rules are covered by `refresh_service.rs`.

use axum::{
    Router,
    http::{HeaderMap, Method, StatusCode, header},
};
use serde_json::Value;

use super::{
    app::{json_request, send_as, send_request},
    auth_scenarios::{PASSWORD, login_request, new_email, register},
    fixtures::new_task_id,
    scenarios::task_body,
};

/// A signed-in browser: the access token and the refresh cookie (`toron_refresh=…`).
#[derive(Clone, Debug)]
pub struct Browser {
    pub access_token: String,
    pub cookie: String,
}

/// Returns the `name=value` pair of the refresh cookie set by `headers`, if any, and whether
/// it deletes the cookie.
pub fn set_cookie(headers: &HeaderMap) -> Option<(String, bool)> {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.starts_with("toron_refresh="))
        .map(|value| {
            let pair = value.split(';').next().unwrap_or_default().to_owned();
            (pair, value.contains("Max-Age=0"))
        })
}

/// Registers a new account and signs in, keeping the refresh cookie.
pub async fn signed_in_browser(app: &Router) -> Browser {
    let email = new_email();
    assert_eq!(register(app, &email, PASSWORD).await, StatusCode::ACCEPTED);
    let (status, headers, body) = send_request(app, login_request(&email, PASSWORD)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (cookie, deleted) = set_cookie(&headers).expect("sign-in sets the refresh cookie");
    assert!(!deleted);
    Browser {
        access_token: body["access_token"].as_str().expect("token").to_owned(),
        cookie,
    }
}

/// Posts to `path` with `cookie` (if any) and returns the status, headers and body.
pub async fn post_with_cookie(
    app: &Router,
    path: &str,
    cookie: Option<&str>,
) -> (StatusCode, HeaderMap, Value) {
    let mut request = json_request(Method::POST, path, None);
    if let Some(cookie) = cookie {
        request
            .headers_mut()
            .insert(header::COOKIE, cookie.parse().expect("header"));
    }
    send_request(app, request).await
}

/// Sign-in sets an `HttpOnly` cookie limited to the account endpoints; refreshing with it
/// gives a working access token and rotates the cookie.
pub async fn refresh_rotates_the_cookie(app: &Router) {
    let browser = signed_in_browser(app).await;

    let (status, headers, body) =
        post_with_cookie(app, "/api/auth/refresh", Some(&browser.cookie)).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    let (rotated, deleted) = set_cookie(&headers).expect("a new cookie");
    assert!(!deleted);
    assert_ne!(rotated, browser.cookie, "the refresh token is single use");
    let raw_cookie = headers[header::SET_COOKIE].to_str().expect("ascii");
    assert!(raw_cookie.contains("HttpOnly") && raw_cookie.contains("Path=/api/auth"));
    let access = body["access_token"].as_str().expect("access token");
    let (created, _) = send_as(
        app,
        access,
        Method::PUT,
        &format!("/api/tasks/{}", new_task_id()),
        Some(task_body("Refreshed")),
    )
    .await;
    assert_eq!(created, StatusCode::OK, "the new access token works");
}

/// A token used again right after its rotation (another tab) still gets an access token, but
/// no new cookie: the browser already has the successor.
pub async fn a_concurrent_refresh_does_not_sign_out(app: &Router) {
    let browser = signed_in_browser(app).await;
    let (first, _, _) = post_with_cookie(app, "/api/auth/refresh", Some(&browser.cookie)).await;
    assert_eq!(first, StatusCode::OK);

    let (second, headers, body) =
        post_with_cookie(app, "/api/auth/refresh", Some(&browser.cookie)).await;

    assert_eq!(second, StatusCode::OK, "{body}");
    assert!(body["access_token"].is_string());
    assert_eq!(set_cookie(&headers), None);
}

/// Sign-out revokes the session: neither the cookie nor its successor work afterwards, and the
/// cookie is deleted.
pub async fn sign_out_revokes_the_session(app: &Router) {
    let browser = signed_in_browser(app).await;
    let (_, headers, _) = post_with_cookie(app, "/api/auth/refresh", Some(&browser.cookie)).await;
    let (successor, _) = set_cookie(&headers).expect("rotated cookie");

    let (status, headers, _) = post_with_cookie(app, "/api/auth/logout", Some(&successor)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(set_cookie(&headers).map(|(_, deleted)| deleted), Some(true));

    for cookie in [&browser.cookie, &successor] {
        let (status, headers, body) =
            post_with_cookie(app, "/api/auth/refresh", Some(cookie)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
        assert_eq!(body["error"], "unauthorized");
        assert_eq!(set_cookie(&headers).map(|(_, deleted)| deleted), Some(true));
    }
}

/// Refreshing without a cookie, or with a forged one, is refused; signing out without one is
/// harmless.
pub async fn refresh_needs_a_valid_cookie(app: &Router) {
    let (missing, _, _) = post_with_cookie(app, "/api/auth/refresh", None).await;
    assert_eq!(missing, StatusCode::UNAUTHORIZED);
    let forged = format!("toron_refresh={}", "A".repeat(43));
    let (unknown, _, _) = post_with_cookie(app, "/api/auth/refresh", Some(&forged)).await;
    assert_eq!(unknown, StatusCode::UNAUTHORIZED);
    let (logout, _, _) = post_with_cookie(app, "/api/auth/logout", None).await;
    assert_eq!(logout, StatusCode::NO_CONTENT);
}
