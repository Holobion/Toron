//! Reminder scenarios of the write API, run against the in-memory store and PostgreSQL.

use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};
use toron_backend::domain::{LocalDateTime, ReminderId, TaskId, UserId};

use super::{
    app::send_as,
    auth_scenarios::{User, signed_up_user},
    scenarios::create_task,
};

const DUE_AT: &str = "2026-01-31T10:00";
/// When the recorded reminders were shown.
pub const SHOWN: &str = "2026-01-31T09:00:00.000000Z";

/// The URI of the reminder of `user` about `task`, or about planning the next day, at [`DUE_AT`].
pub fn reminder_uri(user: &User, task: Option<&str>) -> String {
    let owner = UserId::parse(&user.id).expect("user id");
    let task = task.map(|raw| TaskId::parse(raw).expect("task id"));
    let due_at = LocalDateTime::parse(DUE_AT).expect("moment");
    format!(
        "/api/reminders/{}",
        ReminderId::for_moment(owner, task, due_at)
    )
}

/// A shown reminder is recorded, several times without a conflict, for a task and for the planning.
pub async fn reminders_are_recorded(app: &Router) {
    let user = signed_up_user(app).await;
    let task = create_task(app, &user).await;
    for task in [Some(task.as_str()), None] {
        let uri = reminder_uri(&user, task);
        let body = json!({
            "owner_id": user.id, "task_id": task, "due_at": DUE_AT, "shown_at": SHOWN,
        });
        for _ in 0..2 {
            let sent = Some(body.clone());
            let (status, answer) = send_as(app, &user.token, Method::PUT, &uri, sent).await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            assert_eq!(answer["task_id"], json!(task));
            assert_eq!(answer["due_at"], DUE_AT);
            assert_eq!(answer["shown_at"], SHOWN);
        }
    }
}

/// A reminder needs the id derived from its owner, its task and its moment, and a task of its
/// owner.
pub async fn invalid_reminders_are_rejected(app: &Router) {
    let user = signed_up_user(app).await;
    let other = signed_up_user(app).await;
    let foreign = create_task(app, &other).await;
    let planning = reminder_uri(&user, None);
    for (uri, body, field) in [
        (
            reminder_uri(&other, None),
            json!({ "due_at": DUE_AT, "shown_at": SHOWN }),
            "due_at",
        ),
        (
            planning.clone(),
            json!({ "due_at": "2026-01-31T10:01", "shown_at": SHOWN }),
            "due_at",
        ),
        (
            planning.clone(),
            json!({ "due_at": "2026-02-30T10:00", "shown_at": SHOWN }),
            "due_at",
        ),
        (planning.clone(), json!({ "due_at": DUE_AT }), "shown_at"),
        (
            reminder_uri(&user, Some(&foreign)),
            json!({ "task_id": foreign, "due_at": DUE_AT, "shown_at": SHOWN }),
            "task_id",
        ),
        (
            planning.clone(),
            json!({ "owner_id": other.id, "due_at": DUE_AT, "shown_at": SHOWN }),
            "owner_id",
        ),
    ] {
        let (status, answer) = send_as(app, &user.token, Method::PUT, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
        assert_eq!(answer["fields"][0]["field"], field, "{answer}");
    }
    let (status, _) = send_as(app, "", Method::PUT, &planning, Some(Value::Null)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
