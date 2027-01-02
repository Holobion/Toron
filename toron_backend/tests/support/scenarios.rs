//! Write API scenarios, run against the in-memory store and against PostgreSQL. Every request
//! is made by a signed-in user.

use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};

use super::{
    app::send_as,
    auth_scenarios::{User, signed_up_user},
    fixtures::{CREATED, UPDATED, new_contribution_id, new_task_id},
};

const MICROS_CREATED: &str = "2026-01-01T10:00:00.000000Z";
const MICROS_UPDATED: &str = "2026-01-02T10:00:00.000000Z";
const MICROS_NOW: &str = "2026-02-01T08:00:00.000000Z";

/// A valid `PUT /api/tasks/{id}` body, without `owner_id` (the owner is the caller).
pub fn task_body(title: &str) -> Value {
    json!({
        "title": title,
        "description": "  Some details ",
        "status": "todo",
        "created_at": CREATED,
        "updated_at": CREATED,
    })
}

/// A valid `PUT /api/contributions/{id}` body, without `owner_id`.
pub fn contribution_body(task: &str, content: &str) -> Value {
    json!({
        "task_id": task,
        "content": content,
        "created_at": CREATED,
        "updated_at": CREATED,
    })
}

/// Creates a task of `user` and returns its id.
pub async fn create_task(app: &Router, user: &User) -> String {
    let task = new_task_id().to_string();
    let (status, body) = send_as(
        app,
        &user.token,
        Method::PUT,
        &format!("/api/tasks/{task}"),
        Some(task_body("Write")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    task
}

/// Creates a contribution of `user` on `task` and returns its id.
pub async fn create_contribution(app: &Router, user: &User, task: &str) -> String {
    let contribution = new_contribution_id().to_string();
    let (status, body) = send_as(
        app,
        &user.token,
        Method::PUT,
        &format!("/api/contributions/{contribution}"),
        Some(contribution_body(task, "Note")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    contribution
}

/// PUT creates then replaces a task, PATCH changes one field, DELETE soft deletes it once.
pub async fn task_lifecycle(app: &Router) {
    let user = signed_up_user(app).await;
    let task = new_task_id().to_string();
    let uri = format!("/api/tasks/{task}");
    let send = |method, body| send_as(app, &user.token, method, &uri, body);

    let (status, body) = send(Method::PUT, Some(task_body(" Write "))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "id": task,
            "owner_id": user.id,
            "title": "Write",
            "description": "Some details",
            "status": "todo",
            "schedule": "whenever",
            "priority": "p3",
            "abandoned_at": null,
            "carried_from": null,
            "triaged_at": null,
            "to_deepen_since": null,
            "created_at": MICROS_CREATED,
            "updated_at": MICROS_CREATED,
            "deleted_at": null,
        })
    );

    let mut replacement = task_body("Rewrite");
    replacement["updated_at"] = json!(UPDATED);
    replacement["description"] = Value::Null;
    replacement["owner_id"] = json!(user.id);
    let (status, body) = send(Method::PUT, Some(replacement)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "Rewrite");
    assert_eq!(body["description"], "");
    assert_eq!(body["updated_at"], MICROS_UPDATED);

    let (status, body) = send(Method::PATCH, Some(json!({ "status": "doing" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "doing");
    assert_eq!(body["title"], "Rewrite");
    assert_eq!(body["updated_at"], MICROS_NOW);

    let (status, body) = send(Method::DELETE, None).await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, Value::Null));
    let (status, _) = send(Method::DELETE, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "deleting twice succeeds");

    let (status, body) = send(Method::PATCH, Some(json!({ "title": "Late" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");
    let (status, body) = send(Method::PUT, Some(task_body("Back"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "conflict");
}

/// A schedule is set by PUT or PATCH and returned in its canonical form, and a client that does
/// not know the field never resets it.
pub async fn task_schedule_is_kept_for_older_clients(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));

    let mut scheduled = task_body("Write");
    scheduled["schedule"] = json!("at:2027-01-02T14:00");
    let (status, body) = send(Method::PUT, scheduled).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["schedule"], "at:2027-01-02T14:00");

    let (status, body) = send(Method::PUT, task_body("From an older client")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "From an older client");
    assert_eq!(body["schedule"], "at:2027-01-02T14:00");

    let (status, body) = send(Method::PATCH, json!({ "status": "doing" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["schedule"], "at:2027-01-02T14:00");

    let window = "window:2027-01-02T14:00/2027-01-02T15:30";
    for schedule in [window, "deadline:2027-01-08", "whenever"] {
        let (status, body) = send(Method::PATCH, json!({ "schedule": schedule })).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["schedule"], schedule);
    }
}

/// A priority is set by PUT or PATCH, and a client that does not know the field never resets it.
pub async fn task_priority_is_kept_for_older_clients(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));

    let mut important = task_body("Write");
    important["priority"] = json!("p1");
    let (status, body) = send(Method::PUT, important).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["priority"], "p1");

    let (status, body) = send(Method::PUT, task_body("From an older client")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["priority"], "p1");

    for priority in ["p2", "p3", "p4", "p5", "p1"] {
        let (status, body) = send(Method::PATCH, json!({ "priority": priority })).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["priority"], priority);
        assert_eq!(body["title"], "From an older client");
    }
}

/// Abandoning a task keeps its status, `null` resumes it, and a client that does not know the
/// field never resumes it by accident.
pub async fn task_abandonment_can_be_undone(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));
    send(Method::PUT, task_body("Write")).await;

    let (status, body) = send(Method::PATCH, json!({ "abandoned_at": UPDATED })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["abandoned_at"], MICROS_UPDATED);
    assert_eq!(body["status"], "todo");

    for (method, body) in [
        (Method::PUT, task_body("From an older client")),
        (Method::PATCH, json!({ "priority": "p1" })),
    ] {
        let (status, body) = send(method, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["abandoned_at"], MICROS_UPDATED);
    }

    let (status, body) = send(Method::PATCH, json!({ "abandoned_at": null })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["abandoned_at"], Value::Null);

    let (status, body) = send(Method::PATCH, json!({ "abandoned_at": "never" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "abandoned_at");
}

/// A carried over task remembers its first day, `null` forgets it, and an older client keeps it.
pub async fn task_carry_over_can_be_undone(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));
    let mut carried = task_body("Write");
    carried["carried_from"] = json!("2027-01-04");
    for (method, body) in [
        (Method::PUT, carried),
        (Method::PUT, task_body("From an older client")),
        (Method::PATCH, json!({ "schedule": "deadline:2027-01-05" })),
    ] {
        let (status, body) = send(method, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["carried_from"], "2027-01-04");
    }

    let (status, body) = send(Method::PATCH, json!({ "carried_from": null })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["carried_from"], Value::Null);

    let (status, body) = send(Method::PATCH, json!({ "carried_from": "2027-02-30" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "carried_from");
}

/// A sorted task stays sorted: neither an older client nor a late device forgets it.
pub async fn a_sorted_task_stays_sorted(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));
    send(Method::PUT, task_body("Write")).await;
    for (method, body) in [
        (Method::PATCH, json!({ "triaged_at": UPDATED })),
        (Method::PATCH, json!({ "triaged_at": CREATED })),
        (
            Method::PATCH,
            json!({ "triaged_at": null, "priority": "p1" }),
        ),
        (Method::PUT, task_body("From an older client")),
    ] {
        let (status, body) = send(method, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["triaged_at"], MICROS_UPDATED);
    }

    let (status, body) = send(Method::PATCH, json!({ "triaged_at": "never" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "triaged_at");
}

/// The mark "to deepen" is set by PUT or PATCH and removed by `null`, and a client that does not
/// know the field keeps it. A change of `updated_at` alone is refused.
pub async fn a_task_to_deepen_is_kept_for_older_clients(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/tasks/{}", new_task_id());
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));
    let mut marked = task_body("Write");
    marked["to_deepen_since"] = json!(UPDATED);
    for (method, body) in [
        (Method::PUT, marked),
        (Method::PUT, task_body("From an older client")),
        (Method::PATCH, json!({ "status": "doing" })),
    ] {
        let (status, body) = send(method, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["to_deepen_since"], MICROS_UPDATED);
    }

    for (sent, stored) in [
        (Value::Null, Value::Null),
        (json!(UPDATED), json!(MICROS_UPDATED)),
    ] {
        let (status, body) = send(Method::PATCH, json!({ "to_deepen_since": sent })).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["to_deepen_since"], stored);
    }

    let (status, body) = send(Method::PATCH, json!({ "to_deepen_since": "later" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "to_deepen_since");
    let (status, _) = send(Method::PATCH, json!({ "updated_at": UPDATED })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// PUT, PATCH and DELETE of a contribution; deleting its task deletes it too.
pub async fn contribution_lifecycle(app: &Router) {
    let user = signed_up_user(app).await;
    let task = create_task(app, &user).await;
    let contribution = new_contribution_id().to_string();
    let uri = format!("/api/contributions/{contribution}");
    let token = user.token.as_str();
    let send =
        |method, uri: String, body| async move { send_as(app, token, method, &uri, body).await };

    let (status, body) = send(
        Method::PUT,
        uri.clone(),
        Some(contribution_body(&task, " Started ")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "id": contribution,
            "task_id": task,
            "owner_id": user.id,
            "content": "Started",
            "created_at": MICROS_CREATED,
            "updated_at": MICROS_CREATED,
            "deleted_at": null,
        })
    );

    let patch = json!({ "content": "Half done", "updated_at": UPDATED });
    let (status, body) = send(Method::PATCH, uri.clone(), Some(patch)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["content"], "Half done");
    assert_eq!(body["updated_at"], MICROS_UPDATED);

    let (status, _) = send(Method::DELETE, format!("/api/tasks/{task}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        Method::PATCH,
        uri.clone(),
        Some(json!({ "content": "Late" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "deleting the task deleted its entries"
    );
    let (status, _) = send(Method::DELETE, uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

/// A contribution must point to an active task of its owner.
pub async fn contribution_needs_a_task_of_its_owner(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = format!("/api/contributions/{}", new_contribution_id());

    let (status, response) = send_as(
        app,
        &user.token,
        Method::PUT,
        &uri,
        Some(contribution_body(&new_task_id().to_string(), "Hi")),
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["fields"][0]["field"], "task_id");
}

/// User B can neither read nor change anything of user A: every attempt on A's ids fails as if
/// they did not exist (or conflicts, for a PUT), and A's rows stay unchanged.
pub async fn users_are_isolated(app: &Router) {
    let alice = signed_up_user(app).await;
    let bob = signed_up_user(app).await;
    let task = create_task(app, &alice).await;
    let entry = create_contribution(app, &alice, &task).await;
    let task_uri = format!("/api/tasks/{task}");
    let entry_uri = format!("/api/contributions/{entry}");

    let attempts = [
        (
            Method::PUT,
            &task_uri,
            Some(task_body("Mine now")),
            StatusCode::CONFLICT,
        ),
        (
            Method::PATCH,
            &task_uri,
            Some(json!({ "title": "Mine" })),
            StatusCode::NOT_FOUND,
        ),
        (Method::DELETE, &task_uri, None, StatusCode::NOT_FOUND),
        (
            Method::PUT,
            &entry_uri,
            Some(contribution_body(&task, "Mine")),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            Method::PATCH,
            &entry_uri,
            Some(json!({ "content": "Mine" })),
            StatusCode::NOT_FOUND,
        ),
        (Method::DELETE, &entry_uri, None, StatusCode::NOT_FOUND),
    ];
    for (method, uri, body, expected) in attempts {
        let (status, response) = send_as(app, &bob.token, method.clone(), uri, body).await;
        assert_eq!(status, expected, "{method} {uri}: {response}");
    }

    let new_entry = format!("/api/contributions/{}", new_contribution_id());
    let (status, response) = send_as(
        app,
        &bob.token,
        Method::PUT,
        &new_entry,
        Some(contribution_body(&task, "On your task")),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{response}");
    assert_eq!(response["fields"][0]["field"], "task_id");

    let (status, body) = send_as(
        app,
        &alice.token,
        Method::PATCH,
        &task_uri,
        Some(json!({ "status": "doing" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "Alice's task is intact");
    assert_eq!(body["title"], "Write");
    let (status, body) = send_as(
        app,
        &alice.token,
        Method::PATCH,
        &entry_uri,
        Some(json!({ "content": "Still mine" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "Alice's entry is intact");
    assert_eq!(body["owner_id"], alice.id);
}

/// A body may name its owner, but only the caller: claiming another user is refused.
pub async fn claiming_another_owner_is_refused(app: &Router) {
    let alice = signed_up_user(app).await;
    let bob = signed_up_user(app).await;
    let task = create_task(app, &bob).await;
    let mut task_claim = task_body("Bob's?");
    task_claim["owner_id"] = json!(alice.id);
    let mut entry_claim = contribution_body(&task, "Alice's?");
    entry_claim["owner_id"] = json!(alice.id);

    for (uri, body) in [
        (format!("/api/tasks/{}", new_task_id()), task_claim),
        (
            format!("/api/contributions/{}", new_contribution_id()),
            entry_claim,
        ),
    ] {
        let (status, response) = send_as(app, &bob.token, Method::PUT, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        assert_eq!(
            response["fields"],
            json!([{ "field": "owner_id", "message": "must be the signed-in user" }])
        );
    }
}
