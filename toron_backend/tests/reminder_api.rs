//! Reminder API over HTTP on the in-memory store, and on PostgreSQL for the ignored tests
//! (run with `DATABASE_URL` and `cargo test -- --include-ignored`).

mod support;

use std::sync::Arc;

use sqlx::PgPool;
use support::{
    app::{memory_app, postgres_app},
    fixtures::{at, new_user_id},
    reminder_scenarios::{self as scenarios, SHOWN},
};
use toron_backend::{
    domain::{LocalDateTime, ReminderId, UserId},
    repositories::{ReminderRepository, memory::MemoryStore, postgres::PgReminderRepository},
    services::{FixedClock, ReminderDraft, ReminderService},
};

#[tokio::test]
async fn reminders_are_recorded() {
    scenarios::reminders_are_recorded(&memory_app()).await;
}

#[tokio::test]
async fn invalid_reminders_are_rejected() {
    scenarios::invalid_reminders_are_rejected(&memory_app()).await;
}

#[tokio::test]
async fn reminders_are_forgotten_after_a_month() {
    let store = Arc::new(MemoryStore::default());
    let owner = new_user_id();
    for (now, due_at, kept) in [
        ("2027-01-01T18:00:00Z", "2027-01-01T18:00", 1),
        ("2027-01-31T17:00:00Z", "2027-01-31T17:00", 2),
        ("2027-01-31T19:00:00Z", "2027-01-31T19:00", 2),
    ] {
        let clock = Arc::new(FixedClock(at(now)));
        let service = ReminderService::new(store.clone(), store.clone(), clock);
        let due_at = LocalDateTime::parse(due_at).expect("moment");
        let draft = ReminderDraft {
            task_id: None,
            due_at,
            shown_at: at(now),
        };
        let id = ReminderId::for_moment(owner, None, due_at);
        service.put(owner, id, draft).await.expect("recorded");
        assert_eq!(store.reminder_count(), kept, "{now}");
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn reminders_are_recorded_on_postgres(pool: PgPool) {
    let app = postgres_app(pool.clone());
    scenarios::reminders_are_recorded(&app).await;

    let owner = sqlx::query_scalar("SELECT DISTINCT owner_id FROM reminders")
        .fetch_one(&pool)
        .await
        .expect("one owner");
    let owner = UserId::from_uuid(owner).expect("owner id");
    let repository = PgReminderRepository::new(pool.clone());
    for (other, limit, kept) in [
        (owner, SHOWN, 2),
        (new_user_id(), "2026-02-01T00:00:00Z", 2),
        (owner, "2026-02-01T00:00:00Z", 0),
    ] {
        repository
            .forget_before(other, at(limit))
            .await
            .expect("forgotten");
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM reminders")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(count, kept, "{limit}");
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn invalid_reminders_are_rejected_on_postgres(pool: PgPool) {
    scenarios::invalid_reminders_are_rejected(&postgres_app(pool)).await;
}
