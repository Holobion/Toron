//! `POST /api/auth/register`, `/login`, `/refresh` and `/logout`, rate limited per client
//! address, and the [`AuthenticatedUser`] extractor that guards the other endpoints.

mod authenticated_user;
mod body;
mod client_address;
mod refresh_cookie;

use std::time::Instant;

use axum::{
    Json,
    extract::{Request, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, SET_COOKIE},
    },
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::{AppState, extract::JsonBody};
use crate::{
    error::ApiError,
    services::{Grant, ServiceError},
};
pub use authenticated_user::AuthenticatedUser;
pub use body::{CredentialsRequest, TokenResponse, TokenType};
pub use client_address::ClientAddress;
pub use refresh_cookie::{REFRESH_COOKIE_NAME, RefreshCookie};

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

/// Signs in; answers `200` with an access token and sets the refresh token cookie, or `401`
/// for unknown or wrong credentials.
pub async fn login(
    State(state): State<AppState>,
    JsonBody(body): JsonBody<CredentialsRequest>,
) -> Result<Response, ApiError> {
    let (email, password) = body
        .into_credentials(false)
        .map_err(ServiceError::Validation)?;
    let grant = state.auth.login(email, password).await?;
    Ok(grant_response(state.refresh_cookie, grant))
}

/// Exchanges the refresh token cookie for a new access token (and rotates the cookie);
/// answers `401` and deletes the cookie when it is missing, expired, revoked or reused.
pub async fn refresh(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let cookie = state.refresh_cookie;
    let outcome = match RefreshCookie::read(&headers) {
        Some(token) => state.auth.refresh(&token).await,
        None => Err(ServiceError::InvalidSession),
    };
    match outcome {
        Ok(grant) => grant_response(cookie, grant),
        Err(error @ ServiceError::InvalidSession) => {
            ([(SET_COOKIE, cookie.clear())], ApiError::from(error)).into_response()
        }
        Err(error) => ApiError::from(error).into_response(),
    }
}

/// Signs out: revokes the refresh token family of the cookie and deletes the cookie; answers
/// `204` even without a cookie.
pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let clear = [(SET_COOKIE, state.refresh_cookie.clear())];
    if let Some(token) = RefreshCookie::read(&headers)
        && let Err(error) = state.auth.logout(&token).await
    {
        return (clear, ApiError::from(error)).into_response();
    }
    (clear, StatusCode::NO_CONTENT).into_response()
}

fn grant_response(cookie: RefreshCookie, grant: Grant) -> Response {
    let no_store = (CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let body = Json(TokenResponse::from(grant.access));
    match grant.refresh {
        Some(token) => ([no_store, (SET_COOKIE, cookie.set(&token))], body).into_response(),
        None => ([no_store], body).into_response(),
    }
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
