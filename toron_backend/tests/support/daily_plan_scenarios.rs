//! Daily plan scenarios of the write API, run against the in-memory store and PostgreSQL.

use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};
use toron_backend::domain::{DailyPlanId, LocalDate, UserId};

use super::{
    app::send_as,
    auth_scenarios::{User, signed_up_user},
};

const DAY: &str = "2027-01-03";
const MORNING: &str = "2027-01-02T08:00:00.000000Z";
const EVENING: &str = "2027-01-02T19:00:00.000000Z";
const LATE: &str = "2027-01-02T22:00:00.000000Z";

/// The URI of the plan of `user` for [`DAY`].
pub fn plan_uri(user: &User) -> String {
    let owner = UserId::parse(&user.id).expect("user id");
    let day = LocalDate::parse(DAY).expect("day");
    format!("/api/daily-plans/{}", DailyPlanId::for_day(owner, day))
}

/// A valid `PUT /api/daily-plans/{id}` body, created and updated at `at`.
pub fn plan_body(at: &str) -> Value {
    json!({ "day": DAY, "created_at": at, "updated_at": at })
}

/// PUT creates a plan, PATCH settles something, and the PUT of a device that was offline merges.
pub async fn daily_plan_lifecycle(app: &Router) {
    let user = signed_up_user(app).await;
    let uri = plan_uri(&user);
    let send = |method, body| send_as(app, &user.token, method, &uri, Some(body));

    let (status, _) = send(Method::PATCH, json!({ "triaged_at": EVENING })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, body) = send(Method::PUT, plan_body(EVENING)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["owner_id"], user.id);
    assert_eq!(body["day"], DAY);
    assert_eq!(body["triaged_at"], Value::Null);

    let patch = json!({ "triaged_at": EVENING, "updated_at": LATE });
    let (status, body) = send(Method::PATCH, patch).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["triaged_at"], EVENING);
    assert_eq!(body["updated_at"], LATE);

    let (status, body) = send(Method::PUT, plan_body(MORNING)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["triaged_at"], EVENING);
    assert_eq!(body["created_at"], MORNING);
    assert_eq!(body["updated_at"], LATE);
}

/// A user can neither write another user's plan nor give a plan an id of their own choice.
pub async fn daily_plans_are_isolated(app: &Router) {
    let alice = signed_up_user(app).await;
    let bob = signed_up_user(app).await;
    let uri = plan_uri(&alice);
    let (status, _) = send_as(
        app,
        &alice.token,
        Method::PUT,
        &uri,
        Some(plan_body(EVENING)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let put = send_as(app, &bob.token, Method::PUT, &uri, Some(plan_body(LATE))).await;
    assert_eq!(put.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(put.1["fields"][0]["field"], "day");
    let patch = json!({ "triaged_at": LATE });
    let (status, _) = send_as(app, &bob.token, Method::PATCH, &uri, Some(patch)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let mut claim = plan_body(EVENING);
    claim["owner_id"] = json!(alice.id);
    let (status, body) = send_as(app, &bob.token, Method::PUT, &plan_uri(&bob), Some(claim)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"][0]["field"], "owner_id");
}
