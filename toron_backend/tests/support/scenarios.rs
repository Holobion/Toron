//! Write API scenarios, run against the in-memory store and against PostgreSQL.

use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};

use super::{
    app::send,
    fixtures::{CREATED, UPDATED, new_contribution_id, new_task_id, new_user_id},
};

const MICROS_CREATED: &str = "2026-01-01T10:00:00.000000Z";
const MICROS_UPDATED: &str = "2026-01-02T10:00:00.000000Z";
const MICROS_NOW: &str = "2026-02-01T08:00:00.000000Z";

/// A valid `PUT /api/tasks/{id}` body for `owner`.
pub fn task_body(owner: &str, title: &str) -> Value {
    json!({
        "owner_id": owner,
        "title": title,
        "description": "  Some details ",
        "status": "todo",
        "created_at": CREATED,
        "updated_at": CREATED,
    })
}

/// A valid `PUT /api/contributions/{id}` body.
pub fn contribution_body(task: &str, owner: &str, content: &str) -> Value {
    json!({
        "task_id": task,
        "owner_id": owner,
        "content": content,
        "created_at": CREATED,
        "updated_at": CREATED,
    })
}

/// Creates a task with a new owner and returns `(task id, owner id)`.
pub async fn create_task(app: &Router) -> (String, String) {
    let (task, owner) = (new_task_id().to_string(), new_user_id().to_string());
    let (status, _) = send(
        app,
        Method::PUT,
        &format!("/api/tasks/{task}"),
        Some(task_body(&owner, "Write")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    (task, owner)
}

/// PUT creates then replaces a task, PATCH changes one field, DELETE soft deletes it once.
pub async fn task_lifecycle(app: &Router) {
    let (task, owner) = (new_task_id().to_string(), new_user_id().to_string());
    let uri = format!("/api/tasks/{task}");

    let (status, body) = send(app, Method::PUT, &uri, Some(task_body(&owner, " Write "))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "id": task,
            "owner_id": owner,
            "title": "Write",
            "description": "Some details",
            "status": "todo",
            "created_at": MICROS_CREATED,
            "updated_at": MICROS_CREATED,
            "deleted_at": null,
        })
    );

    let mut replacement = task_body(&owner, "Rewrite");
    replacement["updated_at"] = json!(UPDATED);
    replacement["description"] = Value::Null;
    let (status, body) = send(app, Method::PUT, &uri, Some(replacement)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Rewrite");
    assert_eq!(body["description"], "");
    assert_eq!(body["updated_at"], MICROS_UPDATED);

    let (status, body) = send(app, Method::PATCH, &uri, Some(json!({ "status": "doing" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "doing");
    assert_eq!(body["title"], "Rewrite");
    assert_eq!(body["updated_at"], MICROS_NOW);

    let (status, body) = send(app, Method::DELETE, &uri, None).await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, Value::Null));
    let (status, _) = send(app, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "deleting twice succeeds");

    let (status, body) = send(app, Method::PATCH, &uri, Some(json!({ "title": "Late" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");
    let (status, body) = send(app, Method::PUT, &uri, Some(task_body(&owner, "Back"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "conflict");
}

/// A task id already owned by another user cannot be overwritten.
pub async fn task_of_another_owner_is_refused(app: &Router) {
    let (task, _) = create_task(app).await;
    let intruder = new_user_id().to_string();

    let (status, body) = send(
        app,
        Method::PUT,
        &format!("/api/tasks/{task}"),
        Some(task_body(&intruder, "Mine now")),
    )
    .await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "conflict");
}

/// PUT, PATCH and DELETE of a contribution; deleting its task deletes it too.
pub async fn contribution_lifecycle(app: &Router) {
    let (task, owner) = create_task(app).await;
    let contribution = new_contribution_id().to_string();
    let uri = format!("/api/contributions/{contribution}");

    let (status, body) = send(
        app,
        Method::PUT,
        &uri,
        Some(contribution_body(&task, &owner, " Started ")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "id": contribution,
            "task_id": task,
            "owner_id": owner,
            "content": "Started",
            "created_at": MICROS_CREATED,
            "updated_at": MICROS_CREATED,
            "deleted_at": null,
        })
    );

    let patch = json!({ "content": "Half done", "updated_at": UPDATED });
    let (status, body) = send(app, Method::PATCH, &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["content"], "Half done");
    assert_eq!(body["updated_at"], MICROS_UPDATED);

    let (status, _) = send(app, Method::DELETE, &format!("/api/tasks/{task}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(app, Method::PATCH, &uri, Some(json!({ "content": "Late" }))).await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "deleting the task deleted its entries"
    );
    let (status, _) = send(app, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

/// A contribution must point to an active task of the same owner.
pub async fn contribution_needs_a_task_of_its_owner(app: &Router) {
    let (task, _) = create_task(app).await;
    let uri = format!("/api/contributions/{}", new_contribution_id());

    for body in [
        contribution_body(&task, &new_user_id().to_string(), "Hi"),
        contribution_body(&new_task_id().to_string(), &new_user_id().to_string(), "Hi"),
    ] {
        let (status, response) = send(app, Method::PUT, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response["fields"][0]["field"], "task_id");
    }
}
