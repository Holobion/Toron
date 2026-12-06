//! `POST /api/auth/register` and `POST /api/auth/login`, rate limited per client address, and
//! the [`AuthenticatedUser`] extractor that guards the other endpoints.

mod authenticated_user;
mod body;
mod client_address;

use std::time::Instant;

use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::{AppState, extract::JsonBody};
use crate::{error::ApiError, services::ServiceError};
pub use authenticated_user::AuthenticatedUser;
pub use body::{CredentialsRequest, TokenResponse, TokenType};
pub use client_address::ClientAddress;

/// Creates an account; answers `202` whether or not the address already had one.
pub async fn register(
    State(state): State<AppState>,
    JsonBody(body): JsonBody<CredentialsRequest>,
) -> Result<StatusCode, ApiError> {
    let (email, password) = body
        .into_credentials(true)
        .map_err(ServiceError::Validation)?;
    state.auth.register(email, password).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Signs in; answers `200` with an access token, `401` for unknown or wrong credentials.
pub async fn login(
    State(state): State<AppState>,
    JsonBody(body): JsonBody<CredentialsRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    let (email, password) = body
        .into_credentials(false)
        .map_err(ServiceError::Validation)?;
    let token = state.auth.login(email, password).await?;
    Ok(Json(token.into()))
}

/// Middleware refusing with `429` the requests of a client address over the auth rate limit.
pub async fn rate_limit(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let (parts, body) = request.into_parts();
    let client = ClientAddress::of(&parts, state.trust_proxy_headers);
    if let Err(retry) = state.auth_rate_limiter.hit(&client, Instant::now()) {
        tracing::warn!(?client, "auth rate limit reached");
        return ApiError::RateLimited(retry).into_response();
    }
    next.run(Request::from_parts(parts, body)).await
}
