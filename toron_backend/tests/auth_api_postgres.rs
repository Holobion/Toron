//! Sign-up and sign-in on PostgreSQL: the same scenarios as `auth_api.rs`, plus what is stored.
//!
//! Ignored by default: run with `DATABASE_URL` and `cargo test -- --include-ignored`.

mod support;

use sqlx::PgPool;
use support::{
    app::postgres_app,
    auth_scenarios::{self, PASSWORD, new_email, register},
    refresh_scenarios,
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

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn refresh_rotates_the_cookie(pool: PgPool) {
    refresh_scenarios::refresh_rotates_the_cookie(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn a_concurrent_refresh_does_not_sign_out(pool: PgPool) {
    refresh_scenarios::a_concurrent_refresh_does_not_sign_out(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn sign_out_revokes_the_session(pool: PgPool) {
    refresh_scenarios::sign_out_revokes_the_session(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn refresh_needs_a_valid_cookie(pool: PgPool) {
    refresh_scenarios::refresh_needs_a_valid_cookie(&postgres_app(pool)).await;
}

#[sqlx::test]
#[ignore = "needs PostgreSQL (DATABASE_URL), run with --include-ignored"]
async fn stores_refresh_tokens_as_sha256_digests_only(pool: PgPool) {
    let app = postgres_app(pool.clone());
    let browser = refresh_scenarios::signed_in_browser(&app).await;
    let token = browser
        .cookie
        .strip_prefix("toron_refresh=")
        .expect("cookie value");

    let hashes: Vec<Vec<u8>> = sqlx::query_scalar("SELECT token_hash FROM refresh_tokens")
        .fetch_all(&pool)
        .await
        .expect("rows");

    assert_eq!(hashes.len(), 1);
    assert_eq!(hashes[0].len(), 32);
    assert_ne!(hashes[0], token.as_bytes());
    let published: Option<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_publication_tables
         WHERE pubname = 'powersync' AND tablename = 'refresh_tokens'",
    )
    .fetch_optional(&pool)
    .await
    .expect("query");
    assert_eq!(published, None, "refresh tokens are never synchronized");
}
