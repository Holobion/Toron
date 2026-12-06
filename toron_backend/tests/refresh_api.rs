//! `POST /api/auth/refresh` and `POST /api/auth/logout` against the in-memory store.

mod support;

use support::{app::memory_app, refresh_scenarios};

#[tokio::test]
async fn refresh_rotates_the_cookie() {
    refresh_scenarios::refresh_rotates_the_cookie(&memory_app()).await;
}

#[tokio::test]
async fn a_concurrent_refresh_does_not_sign_out() {
    refresh_scenarios::a_concurrent_refresh_does_not_sign_out(&memory_app()).await;
}

#[tokio::test]
async fn sign_out_revokes_the_session() {
    refresh_scenarios::sign_out_revokes_the_session(&memory_app()).await;
}

#[tokio::test]
async fn refresh_needs_a_valid_cookie() {
    refresh_scenarios::refresh_needs_a_valid_cookie(&memory_app()).await;
}
