//! Write API over HTTP on PostgreSQL: the same scenarios as `write_api.rs`.
//!
//! Ignored by default: run with `DATABASE_URL` and `cargo test -- --include-ignored`.

mod support;

use sqlx::PgPool;
use support::{app::postgres_app, scenarios};

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_schedule_is_kept_for_older_clients(pool: PgPool) {
    scenarios::task_schedule_is_kept_for_older_clients(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_priority_is_kept_for_older_clients(pool: PgPool) {
    scenarios::task_priority_is_kept_for_older_clients(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_lifecycle(pool: PgPool) {
    scenarios::task_lifecycle(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn users_are_isolated(pool: PgPool) {
    scenarios::users_are_isolated(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn claiming_another_owner_is_refused(pool: PgPool) {
    scenarios::claiming_another_owner_is_refused(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn contribution_lifecycle(pool: PgPool) {
    scenarios::contribution_lifecycle(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn contribution_needs_a_task_of_its_owner(pool: PgPool) {
    scenarios::contribution_needs_a_task_of_its_owner(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_abandonment_can_be_undone(pool: PgPool) {
    scenarios::task_abandonment_can_be_undone(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn a_sorted_task_stays_sorted(pool: PgPool) {
    scenarios::a_sorted_task_stays_sorted(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_carry_over_can_be_undone(pool: PgPool) {
    scenarios::task_carry_over_can_be_undone(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn a_task_to_deepen_is_kept_for_older_clients(pool: PgPool) {
    scenarios::a_task_to_deepen_is_kept_for_older_clients(&postgres_app(pool)).await;
}
