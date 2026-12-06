//! Typed API errors and their HTTP responses.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

use crate::{
    auth::{RetryAfter, TokenError},
    services::{FieldError, ServiceError},
};

/// Machine-readable kind of an error response.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    MalformedRequest,
    ValidationFailed,
    NotFound,
    Conflict,
    InvalidCredentials,
    Unauthorized,
    TooManyRequests,
    Internal,
}

/// JSON body of every error response.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ErrorBody {
    pub error: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldError>,
}

/// Reason an API request failed, mapped to an HTTP status and an [`ErrorBody`].
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("malformed request: {0}")]
    Malformed(String),
    #[error("too many requests")]
    RateLimited(RetryAfter),
    #[error("missing bearer token")]
    MissingToken,
    #[error("invalid access token: {0}")]
    InvalidToken(TokenError),
    #[error(transparent)]
    Service(#[from] ServiceError),
}

impl ApiError {
    /// Returns the HTTP status and body describing this error.
    pub fn status_and_body(&self) -> (StatusCode, ErrorBody) {
        let (status, error, message, fields) = match self {
            Self::Malformed(reason) => (
                StatusCode::BAD_REQUEST,
                ErrorCode::MalformedRequest,
                reason.clone(),
                Vec::new(),
            ),
            Self::Service(ServiceError::Validation(fields)) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorCode::ValidationFailed,
                "the request contains invalid fields".to_owned(),
                fields.clone(),
            ),
            Self::Service(error @ ServiceError::NotFound(_)) => (
                StatusCode::NOT_FOUND,
                ErrorCode::NotFound,
                error.to_string(),
                Vec::new(),
            ),
            Self::Service(error @ ServiceError::Conflict(_)) => (
                StatusCode::CONFLICT,
                ErrorCode::Conflict,
                error.to_string(),
                Vec::new(),
            ),
            Self::Service(error @ ServiceError::InvalidCredentials) => (
                StatusCode::UNAUTHORIZED,
                ErrorCode::InvalidCredentials,
                error.to_string(),
                Vec::new(),
            ),
            Self::Service(error @ ServiceError::InvalidSession) => (
                StatusCode::UNAUTHORIZED,
                ErrorCode::Unauthorized,
                error.to_string(),
                Vec::new(),
            ),
            Self::MissingToken => (
                StatusCode::UNAUTHORIZED,
                ErrorCode::Unauthorized,
                "an access token is required (Authorization: Bearer <token>)".to_owned(),
                Vec::new(),
            ),
            Self::InvalidToken(reason) => (
                StatusCode::UNAUTHORIZED,
                ErrorCode::Unauthorized,
                reason.to_string(),
                Vec::new(),
            ),
            Self::RateLimited(_) | Self::Service(ServiceError::TooManyAttempts(_)) => (
                StatusCode::TOO_MANY_REQUESTS,
                ErrorCode::TooManyRequests,
                "too many attempts, retry later".to_owned(),
                Vec::new(),
            ),
            Self::Service(ServiceError::Repository(_) | ServiceError::Internal(_)) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorCode::Internal,
                "internal server error".to_owned(),
                Vec::new(),
            ),
        };
        (
            status,
            ErrorBody {
                error,
                message,
                fields,
            },
        )
    }

    /// Returns the `WWW-Authenticate` challenge of a token error (RFC 6750).
    fn challenge(&self) -> Option<HeaderValue> {
        match self {
            Self::MissingToken => Some(HeaderValue::from_static("Bearer")),
            Self::InvalidToken(_) => {
                Some(HeaderValue::from_static("Bearer error=\"invalid_token\""))
            }
            _ => None,
        }
    }

    /// Returns how long the client should wait before retrying, for rate limited requests.
    pub fn retry_after(&self) -> Option<RetryAfter> {
        match self {
            Self::RateLimited(retry) | Self::Service(ServiceError::TooManyAttempts(retry)) => {
                Some(*retry)
            }
            _ => None,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body) = self.status_and_body();
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        }
        let mut response = (status, Json(body)).into_response();
        if let Some(challenge) = self.challenge() {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, challenge);
        }
        if let Some(RetryAfter(delay)) = self.retry_after() {
            let seconds = (delay.as_secs() + u64::from(delay.subsec_nanos() > 0)).max(1);
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{repositories::RepositoryError, services::Entity};

    #[test]
    fn maps_each_error_to_its_status() {
        let cases = [
            (
                ApiError::Malformed("bad json".into()),
                StatusCode::BAD_REQUEST,
            ),
            (
                ServiceError::invalid("title", "must not be empty").into(),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                ServiceError::NotFound(Entity::Task).into(),
                StatusCode::NOT_FOUND,
            ),
            (
                ServiceError::Conflict(Entity::Contribution).into(),
                StatusCode::CONFLICT,
            ),
            (
                ServiceError::Repository(RepositoryError::Database(sqlx::Error::PoolTimedOut))
                    .into(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
            (
                ServiceError::InvalidCredentials.into(),
                StatusCode::UNAUTHORIZED,
            ),
            (
                ApiError::RateLimited(RetryAfter(Duration::from_secs(3))),
                StatusCode::TOO_MANY_REQUESTS,
            ),
            (ApiError::MissingToken, StatusCode::UNAUTHORIZED),
            (
                ApiError::InvalidToken(TokenError::Expired),
                StatusCode::UNAUTHORIZED,
            ),
            (
                ServiceError::Internal("argon2".into()).into(),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        ];
        for (error, status) in cases {
            assert_eq!(error.status_and_body().0, status, "{error}");
        }
    }

    #[test]
    fn validation_errors_list_the_fields() {
        let error: ApiError = ServiceError::invalid("title", "must not be empty").into();
        let (_, body) = error.status_and_body();
        assert_eq!(
            serde_json::to_value(body).expect("json"),
            serde_json::json!({
                "error": "validation_failed",
                "message": "the request contains invalid fields",
                "fields": [{ "field": "title", "message": "must not be empty" }]
            })
        );
    }

    #[test]
    fn rate_limited_responses_say_when_to_retry() {
        let response =
            ApiError::RateLimited(RetryAfter(Duration::from_millis(2500))).into_response();
        assert_eq!(response.headers()[header::RETRY_AFTER], "3");
    }

    #[test]
    fn internal_errors_hide_the_cause() {
        let error: ApiError =
            ServiceError::Repository(RepositoryError::Database(sqlx::Error::PoolTimedOut)).into();
        assert_eq!(error.status_and_body().1.message, "internal server error");
    }
}
