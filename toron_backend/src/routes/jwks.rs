use axum::{
    Json,
    extract::State,
    http::{HeaderValue, header},
    response::IntoResponse,
};

use super::AppState;
use crate::auth::JwkSet;

/// How long verifiers such as PowerSync may cache the key set.
const CACHE_CONTROL: HeaderValue = HeaderValue::from_static("public, max-age=300");

/// Handles `GET /.well-known/jwks.json`: the public keys that verify access tokens.
pub async fn jwks(State(state): State<AppState>) -> impl IntoResponse {
    let body = JwkSet {
        keys: vec![state.token_key.public_jwk().clone()],
    };
    ([(header::CACHE_CONTROL, CACHE_CONTROL)], Json(body))
}
