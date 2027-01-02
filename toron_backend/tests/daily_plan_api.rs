//! Daily plan API over HTTP on the in-memory store, and on PostgreSQL for the ignored tests
//! (run with `DATABASE_URL` and `cargo test -- --include-ignored`).

mod support;

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;
use support::{
    app::{memory_app, postgres_app, send_as},
    auth_scenarios::signed_up_user,
    daily_plan_scenarios::{self as scenarios, plan_uri},
};

#[tokio::test]
async fn daily_plan_lifecycle() {
    scenarios::daily_plan_lifecycle(&memory_app()).await;
}

#[tokio::test]
async fn daily_plans_are_isolated() {
    scenarios::daily_plans_are_isolated(&memory_app()).await;
}

#[tokio::test]
async fn the_ritual_is_recorded() {
    scenarios::the_ritual_is_recorded(&memory_app()).await;
}

#[tokio::test]
async fn invalid_bodies_are_rejected() {
    let app = memory_app();
    let user = signed_up_user(&app).await;
    let uri = plan_uri(&user);
    let invalid = json!({
        "day": "2027-02-30",
        "triaged_at": "yesterday",
        "created_at": "2027-01-02T19:00:00Z",
    });
    for (method, body, fields) in [
        (
            Method::PUT,
            invalid,
            vec!["day", "triaged_at", "updated_at"],
        ),
        (Method::PATCH, json!({}), vec!["body"]),
        (
            Method::PATCH,
            json!({ "triaged_at": "later" }),
            vec!["triaged_at"],
        ),
    ] {
        let (status, body) = send_as(&app, &user.token, method, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let names: Vec<_> = body["fields"]
            .as_array()
            .expect("fields")
            .iter()
            .map(|field| field["field"].as_str().expect("name"))
            .collect();
        assert_eq!(names, fields);
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn daily_plan_lifecycle_on_postgres(pool: PgPool) {
    scenarios::daily_plan_lifecycle(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn daily_plans_are_isolated_on_postgres(pool: PgPool) {
    scenarios::daily_plans_are_isolated(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn the_ritual_is_recorded_on_postgres(pool: PgPool) {
    scenarios::the_ritual_is_recorded(&postgres_app(pool)).await;
}
