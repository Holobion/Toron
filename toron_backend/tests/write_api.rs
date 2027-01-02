//! Write API over HTTP on the in-memory store: success paths and request validation.

mod support;

use axum::Router;
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use support::{
    app::{memory_app, send_as},
    auth_scenarios::{User, signed_up_user},
    fixtures::{new_contribution_id, new_task_id},
    scenarios::{self, create_task, task_body},
};
use tower::ServiceExt;

/// A new in-memory app and a user signed in to it.
async fn app_and_user() -> (Router, User) {
    let app = memory_app();
    let user = signed_up_user(&app).await;
    (app, user)
}

fn field_names(body: &Value) -> Vec<&str> {
    body["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|field| field["field"].as_str().expect("field name"))
        .collect()
}

#[tokio::test]
async fn task_lifecycle() {
    scenarios::task_lifecycle(&memory_app()).await;
}

#[tokio::test]
async fn task_schedule_is_kept_for_older_clients() {
    scenarios::task_schedule_is_kept_for_older_clients(&memory_app()).await;
}

#[tokio::test]
async fn task_priority_is_kept_for_older_clients() {
    scenarios::task_priority_is_kept_for_older_clients(&memory_app()).await;
}

#[tokio::test]
async fn task_abandonment_can_be_undone() {
    scenarios::task_abandonment_can_be_undone(&memory_app()).await;
}

#[tokio::test]
async fn a_sorted_task_stays_sorted() {
    scenarios::a_sorted_task_stays_sorted(&memory_app()).await;
}

#[tokio::test]
async fn task_carry_over_can_be_undone() {
    scenarios::task_carry_over_can_be_undone(&memory_app()).await;
}

#[tokio::test]
async fn invalid_schedules_are_rejected() {
    let (app, user) = app_and_user().await;
    let task = create_task(&app, &user).await;
    let uri = format!("/api/tasks/{task}");
    for schedule in [
        "window:2027-01-02T14:00/2027-01-02T13:00",
        "deadline:2027-02-30",
        "at:2027-01-02T14:00Z",
        "tomorrow",
    ] {
        let mut replacement = task_body("Write");
        replacement["schedule"] = json!(schedule);
        for (method, body) in [
            (Method::PUT, replacement),
            (Method::PATCH, json!({ "schedule": schedule })),
        ] {
            let (status, body) = send_as(&app, &user.token, method, &uri, Some(body)).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{schedule}");
            assert_eq!(field_names(&body), ["schedule"]);
        }
    }
}

#[tokio::test]
async fn invalid_priorities_are_rejected() {
    let (app, user) = app_and_user().await;
    let task = create_task(&app, &user).await;
    let uri = format!("/api/tasks/{task}");
    for priority in ["p0", "p6", "P1", ""] {
        let mut replacement = task_body("Write");
        replacement["priority"] = json!(priority);
        for (method, body) in [
            (Method::PUT, replacement),
            (Method::PATCH, json!({ "priority": priority })),
        ] {
            let (status, body) = send_as(&app, &user.token, method, &uri, Some(body)).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{priority}");
            assert_eq!(field_names(&body), ["priority"]);
        }
    }
}

#[tokio::test]
async fn users_are_isolated() {
    scenarios::users_are_isolated(&memory_app()).await;
}

#[tokio::test]
async fn claiming_another_owner_is_refused() {
    scenarios::claiming_another_owner_is_refused(&memory_app()).await;
}

#[tokio::test]
async fn contribution_lifecycle() {
    scenarios::contribution_lifecycle(&memory_app()).await;
}

#[tokio::test]
async fn contribution_needs_a_task_of_its_owner() {
    scenarios::contribution_needs_a_task_of_its_owner(&memory_app()).await;
}

#[tokio::test]
async fn put_task_reports_every_missing_field() {
    let (app, user) = app_and_user().await;
    let uri = format!("/api/tasks/{}", new_task_id());

    let (status, body) = send_as(&app, &user.token, Method::PUT, &uri, Some(json!({}))).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation_failed");
    assert_eq!(
        field_names(&body),
        ["title", "status", "created_at", "updated_at"]
    );
    assert_eq!(body["fields"][0]["message"], "is required");
}

#[tokio::test]
async fn put_task_reports_every_invalid_field() {
    let (app, user) = app_and_user().await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let body = json!({
        "owner_id": "not-a-uuid",
        "title": "   ",
        "description": "a".repeat(5001),
        "status": "Finished",
        "created_at": "yesterday",
        "updated_at": "2026-01-01",
    });

    let (status, body) = send_as(&app, &user.token, Method::PUT, &uri, Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["fields"],
        json!([
            { "field": "owner_id", "message": "must be a UUID" },
            { "field": "title", "message": "must not be empty" },
            { "field": "description", "message": "must be at most 5000 characters" },
            { "field": "status", "message": "must be one of backlog, todo, doing, done" },
            { "field": "created_at", "message": "must be an RFC 3339 date and time, such as 2026-01-31T09:30:00Z" },
            { "field": "updated_at", "message": "must be an RFC 3339 date and time, such as 2026-01-31T09:30:00Z" },
        ])
    );
}

#[tokio::test]
async fn put_task_refuses_an_update_before_creation() {
    let (app, user) = app_and_user().await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let mut body = task_body("Write");
    body["updated_at"] = json!("2025-12-31T23:59:59Z");

    let (status, body) = send_as(&app, &user.token, Method::PUT, &uri, Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["updated_at"]);
}

#[tokio::test]
async fn patch_task_validates_its_fields() {
    let (app, user) = app_and_user().await;
    let task = create_task(&app, &user).await;
    let uri = format!("/api/tasks/{task}");

    let (status, body) = send_as(&app, &user.token, Method::PATCH, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["body"]);

    let invalid = json!({ "title": "", "status": "later", "updated_at": "soon" });
    let (status, body) = send_as(&app, &user.token, Method::PATCH, &uri, Some(invalid)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["title", "status", "updated_at"]);

    let unknown = format!("/api/tasks/{}", new_task_id());
    let (status, _) = send_as(
        &app,
        &user.token,
        Method::PATCH,
        &unknown,
        Some(json!({ "title": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_of_an_unknown_record_is_not_found() {
    let (app, user) = app_and_user().await;
    for uri in [
        format!("/api/tasks/{}", new_task_id()),
        format!("/api/contributions/{}", new_contribution_id()),
    ] {
        let (status, body) = send_as(&app, &user.token, Method::DELETE, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"], "not_found");
    }
}

#[tokio::test]
async fn contribution_bodies_are_validated() {
    let (app, user) = app_and_user().await;
    let uri = format!("/api/contributions/{}", new_contribution_id());

    let (status, body) = send_as(
        &app,
        &user.token,
        Method::PUT,
        &uri,
        Some(json!({ "content": "" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        field_names(&body),
        ["task_id", "content", "created_at", "updated_at"]
    );

    let (status, body) = send_as(&app, &user.token, Method::PATCH, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["content"]);
}

#[tokio::test]
async fn malformed_requests_are_rejected() {
    let (app, user) = app_and_user().await;
    let bearer = format!("Bearer {}", user.token);
    let task_uri = format!("/api/tasks/{}", new_task_id());

    let mut with_extra = task_body("Write");
    with_extra["colour"] = json!("red");
    let wrong_type = json!({ "title": 42 });
    for body in [with_extra, wrong_type, json!([])] {
        let (status, response) =
            send_as(&app, &user.token, Method::PUT, &task_uri, Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(response["error"], "malformed_request");
    }

    let (status, response) =
        send_as(&app, &user.token, Method::DELETE, "/api/tasks/task-1", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(response["message"], "path id must be a UUID");

    let not_json = Request::put(&task_uri)
        .header(header::AUTHORIZATION, &bearer)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{ title"))
        .expect("request");
    let response = app.clone().oneshot(not_json).await.expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let no_content_type = Request::put(&task_uri)
        .header(header::AUTHORIZATION, &bearer)
        .body(Body::from("{}"))
        .expect("request");
    let response = app.oneshot(no_content_type).await.expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let uri = format!("/api/tasks/{}", new_task_id());

    let (app, user) = app_and_user().await;

    let (status, _) = send_as(&app, &user.token, Method::GET, &uri, None).await;

    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn a_task_to_deepen_is_kept_for_older_clients() {
    scenarios::a_task_to_deepen_is_kept_for_older_clients(&memory_app()).await;
}
