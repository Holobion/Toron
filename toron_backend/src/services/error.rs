use std::fmt;

use serde::Serialize;
use thiserror::Error;

use crate::{auth::RetryAfter, repositories::RepositoryError};

/// Kind of record a use case acts on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Entity {
    Task,
    Contribution,
    DailyPlan,
    Reminder,
}

impl fmt::Display for Entity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Task => "task",
            Self::Contribution => "contribution",
            Self::DailyPlan => "daily plan",
            Self::Reminder => "reminder",
        })
    }
}

/// One invalid input field and why it is invalid.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

impl FieldError {
    /// Builds a [`FieldError`] for `field` with the text of `reason`.
    pub fn new(field: &'static str, reason: impl fmt::Display) -> Self {
        Self {
            field,
            message: reason.to_string(),
        }
    }
}

/// Reason a use case failed.
#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("invalid input: {0:?}")]
    Validation(Vec<FieldError>),
    #[error("{0} not found")]
    NotFound(Entity),
    #[error("{0} id is already used by a deleted record or one with another owner or task")]
    Conflict(Entity),
    #[error("invalid email or password")]
    InvalidCredentials,
    #[error("the session expired or was revoked; sign in again")]
    InvalidSession,
    #[error("too many attempts, retry in {} seconds", .0.0.as_secs())]
    TooManyAttempts(RetryAfter),
    #[error("internal error: {0}")]
    Internal(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

impl ServiceError {
    /// Builds a [`ServiceError::Validation`] about a single field.
    pub fn invalid(field: &'static str, reason: impl fmt::Display) -> Self {
        Self::Validation(vec![FieldError::new(field, reason)])
    }
}
