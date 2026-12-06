//! Sign-up and sign-in on PostgreSQL: the same scenarios as `auth_api.rs`, plus what is stored.
//!
//! Ignored by default: run with `DATABASE_URL` and `cargo test -- --include-ignored`.

mod support;

use sqlx::PgPool;
use support::{
    app::postgres_app,
    auth_scenarios::{self, PASSWORD, new_email, register},
};

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn sign_up_then_sign_in(pool: PgPool) {
    auth_scenarios::sign_up_then_sign_in(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn sign_up_does_not_reveal_a_known_address(pool: PgPool) {
    auth_scenarios::sign_up_does_not_reveal_a_known_address(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn sign_in_does_not_reveal_a_known_address(pool: PgPool) {
    auth_scenarios::sign_in_does_not_reveal_a_known_address(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn stores_a_normalized_email_and_an_argon2_hash_only(pool: PgPool) {
    let app = postgres_app(pool.clone());
    let email = new_email();
    register(&app, &format!("  {}  ", email.to_uppercase()), PASSWORD).await;
    register(&app, &email, "another long password").await;

    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT email, password_hash FROM credentials")
            .fetch_all(&pool)
            .await
            .expect("credentials");
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("users");

    assert_eq!(rows.len(), 1, "the second sign-up created nothing");
    assert_eq!(users, 1, "no orphan user either");
    assert_eq!(rows[0].0, email);
    assert!(rows[0].1.starts_with("$argon2id$"));
    assert!(!rows[0].1.contains(PASSWORD));
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn the_schema_refuses_unnormalized_emails(pool: PgPool) {
    let user = uuid::Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, created_at, updated_at) VALUES ($1, now(), now())")
        .bind(user)
        .execute(&pool)
        .await
        .expect("user");

    let result = sqlx::query(
        "INSERT INTO credentials (user_id, email, password_hash, created_at, updated_at)
         VALUES ($1, 'Ada@Example.org', '$argon2id$v=19$x', now(), now())",
    )
    .bind(user)
    .execute(&pool)
    .await;

    assert!(result.is_err());
}
