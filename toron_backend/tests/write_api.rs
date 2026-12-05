//! Write API over HTTP on the in-memory store: success paths and request validation.

mod support;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use support::{
    app::{memory_app, send},
    fixtures::{new_contribution_id, new_task_id, new_user_id},
    scenarios::{self, create_task, task_body},
};
use tower::ServiceExt;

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
async fn task_of_another_owner_is_refused() {
    scenarios::task_of_another_owner_is_refused(&memory_app()).await;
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
    let uri = format!("/api/tasks/{}", new_task_id());

    let (status, body) = send(&memory_app(), Method::PUT, &uri, Some(json!({}))).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation_failed");
    assert_eq!(
        field_names(&body),
        ["owner_id", "title", "status", "created_at", "updated_at"]
    );
    assert_eq!(body["fields"][0]["message"], "is required");
}

#[tokio::test]
async fn put_task_reports_every_invalid_field() {
    let uri = format!("/api/tasks/{}", new_task_id());
    let body = json!({
        "owner_id": "not-a-uuid",
        "title": "   ",
        "description": "a".repeat(5001),
        "status": "Finished",
        "created_at": "yesterday",
        "updated_at": "2026-01-01",
    });

    let (status, body) = send(&memory_app(), Method::PUT, &uri, Some(body)).await;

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
    let uri = format!("/api/tasks/{}", new_task_id());
    let mut body = task_body(&new_user_id().to_string(), "Write");
    body["updated_at"] = json!("2025-12-31T23:59:59Z");

    let (status, body) = send(&memory_app(), Method::PUT, &uri, Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["updated_at"]);
}

#[tokio::test]
async fn patch_task_validates_its_fields() {
    let app = memory_app();
    let (task, _) = create_task(&app).await;
    let uri = format!("/api/tasks/{task}");

    let (status, body) = send(&app, Method::PATCH, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["body"]);

    let invalid = json!({ "title": "", "status": "later", "updated_at": "soon" });
    let (status, body) = send(&app, Method::PATCH, &uri, Some(invalid)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["title", "status", "updated_at"]);

    let unknown = format!("/api/tasks/{}", new_task_id());
    let (status, _) = send(&app, Method::PATCH, &unknown, Some(json!({ "title": "x" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_of_an_unknown_record_is_not_found() {
    let app = memory_app();
    for uri in [
        format!("/api/tasks/{}", new_task_id()),
        format!("/api/contributions/{}", new_contribution_id()),
    ] {
        let (status, body) = send(&app, Method::DELETE, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"], "not_found");
    }
}

#[tokio::test]
async fn contribution_bodies_are_validated() {
    let app = memory_app();
    let uri = format!("/api/contributions/{}", new_contribution_id());

    let (status, body) = send(&app, Method::PUT, &uri, Some(json!({ "content": "" }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        field_names(&body),
        ["task_id", "owner_id", "content", "created_at", "updated_at"]
    );

    let (status, body) = send(&app, Method::PATCH, &uri, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(field_names(&body), ["content"]);
}

#[tokio::test]
async fn malformed_requests_are_rejected() {
    let app = memory_app();
    let task_uri = format!("/api/tasks/{}", new_task_id());

    let mut with_extra = task_body(&new_user_id().to_string(), "Write");
    with_extra["priority"] = json!(1);
    let wrong_type = json!({ "title": 42 });
    for body in [with_extra, wrong_type, json!([])] {
        let (status, response) = send(&app, Method::PUT, &task_uri, Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(response["error"], "malformed_request");
    }

    let (status, response) = send(&app, Method::DELETE, "/api/tasks/task-1", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(response["message"], "path id must be a UUID");

    let not_json = Request::put(&task_uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{ title"))
        .expect("request");
    let response = app.clone().oneshot(not_json).await.expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let no_content_type = Request::put(&task_uri)
        .body(Body::from("{}"))
        .expect("request");
    let response = app.oneshot(no_content_type).await.expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let uri = format!("/api/tasks/{}", new_task_id());

    let (status, _) = send(&memory_app(), Method::GET, &uri, None).await;

    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}
