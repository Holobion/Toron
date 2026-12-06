//! Migrations and SQLx repositories against a real PostgreSQL.
//!
//! Ignored by default: run with `DATABASE_URL` pointing to a PostgreSQL server where the user
//! may create databases, and `cargo test -- --include-ignored`.

mod support;

use axum::http::{Method, StatusCode};
use sqlx::PgPool;
use support::{
    app::{postgres_app, send},
    fixtures::*,
};
use toron_backend::{
    domain::{ContributionContent, Task, TaskStatus, TaskTitle},
    repositories::{
        ContributionRepository, TaskRepository, UserRepository, WriteOutcome,
        postgres::{self, PgContributionRepository, PgTaskRepository, PgUserRepository},
    },
};

async fn stored_task(pool: &PgPool, title: &str) -> Task {
    let (owner, id) = (new_user_id(), new_task_id());
    PgUserRepository::new(pool.clone())
        .ensure_exists(owner, at(CREATED))
        .await
        .expect("user");
    let draft = task_draft(title);
    let task = Task {
        id,
        owner_id: owner,
        title: draft.title,
        description: draft.description,
        status: draft.status,
        created_at: draft.created_at,
        updated_at: draft.updated_at,
        deleted_at: None,
    };
    let outcome = PgTaskRepository::new(pool.clone())
        .upsert(&task)
        .await
        .expect("upsert");
    assert_eq!(outcome, WriteOutcome::Applied);
    task
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn migrations_create_the_core_tables(pool: PgPool) {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables
         WHERE table_schema = 'public' AND table_name IN ('users', 'tasks', 'contributions')
         ORDER BY table_name",
    )
    .fetch_all(&pool)
    .await
    .expect("tables");
    assert_eq!(tables, ["contributions", "tasks", "users"]);

    let statuses: Vec<String> =
        sqlx::query_scalar("SELECT unnest(enum_range(NULL::task_status))::text")
            .fetch_all(&pool)
            .await
            .expect("enum");
    assert_eq!(statuses, ["backlog", "todo", "doing", "done"]);

    postgres::migrate(&pool)
        .await
        .expect("migrations run twice");
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn task_round_trips_through_the_database(pool: PgPool) {
    let task = stored_task(&pool, "Écrire").await;

    let found = PgTaskRepository::new(pool)
        .find(task.id)
        .await
        .expect("find");

    assert_eq!(found, Some(task));
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn upsert_refuses_another_owner(pool: PgPool) {
    let task = stored_task(&pool, "Mine").await;
    let intruder = new_user_id();
    PgUserRepository::new(pool.clone())
        .ensure_exists(intruder, at(CREATED))
        .await
        .expect("user");
    let repository = PgTaskRepository::new(pool);

    let foreign = Task {
        owner_id: intruder,
        title: TaskTitle::parse("Theirs").expect("title"),
        ..task.clone()
    };
    assert_eq!(
        repository.upsert(&foreign).await.expect("upsert"),
        WriteOutcome::Skipped
    );
    assert_eq!(repository.find(task.id).await.expect("find"), Some(task));
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn update_and_soft_delete_cascade_to_contributions(pool: PgPool) {
    let task = stored_task(&pool, "Write").await;
    let tasks = PgTaskRepository::new(pool.clone());
    let contributions = PgContributionRepository::new(pool.clone());
    let draft = contribution_draft(task.id, "Started");
    let contribution = toron_backend::domain::Contribution {
        id: new_contribution_id(),
        task_id: draft.task_id,
        owner_id: task.owner_id,
        content: draft.content,
        created_at: draft.created_at,
        updated_at: draft.updated_at,
        deleted_at: None,
    };
    assert_eq!(
        contributions.upsert(&contribution).await.expect("upsert"),
        WriteOutcome::Applied
    );

    let doing = Task {
        status: TaskStatus::Doing,
        updated_at: at(UPDATED),
        ..task.clone()
    };
    let stranger = new_user_id();
    assert_eq!(
        tasks
            .update(&Task {
                owner_id: stranger,
                ..doing.clone()
            })
            .await
            .expect("update"),
        WriteOutcome::Skipped,
        "another owner cannot update it"
    );
    assert_eq!(
        tasks.update(&doing).await.expect("update"),
        WriteOutcome::Applied
    );

    assert_eq!(
        tasks
            .soft_delete(task.id, stranger, at(NOW))
            .await
            .expect("delete"),
        WriteOutcome::Skipped,
        "another owner cannot delete it"
    );
    assert_eq!(
        tasks
            .soft_delete(task.id, task.owner_id, at(NOW))
            .await
            .expect("delete"),
        WriteOutcome::Applied
    );
    assert_eq!(
        tasks
            .soft_delete(task.id, task.owner_id, at(NOW))
            .await
            .expect("delete"),
        WriteOutcome::Skipped
    );
    let deleted = tasks.find(task.id).await.expect("find").expect("task");
    assert_eq!(deleted.status, TaskStatus::Doing);
    assert_eq!(deleted.deleted_at, Some(at(NOW)));
    let entry = contributions
        .find(contribution.id)
        .await
        .expect("find")
        .expect("contribution");
    assert_eq!(entry.deleted_at, Some(at(NOW)));

    let edited = toron_backend::domain::Contribution {
        content: ContributionContent::parse("Late").expect("content"),
        ..entry
    };
    assert_eq!(
        contributions.update(&edited).await.expect("update"),
        WriteOutcome::Skipped
    );
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn schema_rejects_a_contribution_owned_by_someone_else(pool: PgPool) {
    let task = stored_task(&pool, "Write").await;
    let stranger = new_user_id();
    PgUserRepository::new(pool.clone())
        .ensure_exists(stranger, at(CREATED))
        .await
        .expect("user");

    let result = sqlx::query(
        "INSERT INTO contributions (id, task_id, owner_id, content, created_at, updated_at)
         VALUES ($1, $2, $3, 'x', now(), now())",
    )
    .bind(new_contribution_id().as_uuid())
    .bind(task.id.as_uuid())
    .bind(stranger.as_uuid())
    .execute(&pool)
    .await;

    assert!(
        result.is_err(),
        "the (task_id, owner_id) foreign key must refuse it"
    );
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn health_reports_the_database_up(pool: PgPool) {
    let (status, body) = send(&postgres_app(pool), Method::GET, "/api/health", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["database"], "up");
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn powersync_publication_lists_the_synchronized_tables(pool: PgPool) {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_publication_tables
         WHERE pubname = 'powersync' ORDER BY tablename",
    )
    .fetch_all(&pool)
    .await
    .expect("publication tables");

    assert_eq!(tables, ["contributions", "tasks", "users"]);
}
