//! Daily plan API over HTTP on the in-memory store, and on PostgreSQL for the ignored tests
//! (run with `DATABASE_URL` and `cargo test -- --include-ignored`).

mod support;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::{
    app::{memory_app, postgres_app, send_as},
    auth_scenarios::signed_up_user,
    daily_plan_scenarios::{self as scenarios, EVENING, plan_body, plan_uri},
    scenarios::create_task,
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
async fn late_changes_do_not_go_back_in_time() {
    scenarios::late_changes_do_not_go_back_in_time(&memory_app()).await;
}

#[tokio::test]
async fn invalid_bodies_are_rejected() {
    let app = memory_app();
    let user = signed_up_user(&app).await;
    let uri = plan_uri(&user);
    let invalid = json!({
        "day": "2027-02-30",
        "completed_at": "yesterday",
        "created_at": "2027-01-02T19:00:00Z",
    });
    for (method, body, fields) in [
        (
            Method::PUT,
            invalid,
            vec!["day", "completed_at", "updated_at"],
        ),
        (Method::PATCH, json!({}), vec!["body"]),
        (
            Method::PATCH,
            json!({ "completed_at": "later" }),
            vec!["completed_at"],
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

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn late_changes_do_not_go_back_in_time_on_postgres(pool: PgPool) {
    scenarios::late_changes_do_not_go_back_in_time(&postgres_app(pool)).await;
}

/// Uploads `body` while another upload, of the most important task `task`, is being stored, and
/// returns the answer.
async fn upload_during_another(
    pool: &PgPool,
    method: Method,
    body: Value,
    store_other: &'static str,
) -> (Value, String) {
    let app = postgres_app(pool.clone());
    let user = signed_up_user(&app).await;
    let task = create_task(&app, &user).await;
    let uri = plan_uri(&user);
    if method == Method::PATCH {
        send_as(
            &app,
            &user.token,
            Method::PUT,
            &uri,
            Some(plan_body(EVENING)),
        )
        .await;
    }
    let plan_id = uri.rsplit('/').next().expect("id").to_owned();

    let mut other = pool.begin().await.expect("transaction");
    sqlx::query(store_other)
        .bind(&plan_id)
        .bind(&user.id)
        .bind(&task)
        .execute(&mut *other)
        .await
        .expect("other upload");
    let upload =
        tokio::spawn(async move { send_as(&app, &user.token, method, &uri, Some(body)).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    other.commit().await.expect("committed");
    let (status, answer) = upload.await.expect("upload");
    assert_eq!(status, StatusCode::OK, "{answer}");
    (answer, task)
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn simultaneous_uploads_keep_both_decisions(pool: PgPool) {
    let mut put = plan_body(EVENING);
    put["completed_at"] = json!(EVENING);
    let patch = json!({ "completed_at": EVENING, "updated_at": EVENING });
    for (method, body, store_other) in [
        (
            Method::PUT,
            put,
            "INSERT INTO daily_plans (id, owner_id, day, top_task_id, created_at, updated_at)
             VALUES ($1::uuid, $2::uuid, '2027-01-03', $3::uuid, '2027-01-02T19:00:00Z',
                     '2027-01-02T19:00:00Z')",
        ),
        (
            Method::PATCH,
            patch,
            "UPDATE daily_plans SET top_task_id = $3::uuid
             WHERE id = $1::uuid AND owner_id = $2::uuid",
        ),
    ] {
        let (answer, task) = upload_during_another(&pool, method.clone(), body, store_other).await;
        assert_eq!(answer["top_task_id"], json!(task), "{method}");
        assert_eq!(answer["completed_at"], EVENING, "{method}");
    }
}
