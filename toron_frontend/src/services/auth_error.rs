/// Why a sign-up or sign-in request failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthError {
    /// The email address and password do not match an account.
    InvalidCredentials,
    /// Too many attempts; the backend accepts new ones after this many seconds, when it says so.
    TooManyAttempts { retry_after_seconds: Option<u64> },
    /// The backend refused the values sent (they passed the form's checks, so this is rare).
    Rejected,
    /// The backend could not be reached (offline, or the server is down).
    Unreachable,
    /// The backend answered something unexpected.
    Unexpected,
}

impl AuthError {
    /// Classifies a failed answer of the backend from its HTTP `status` and `Retry-After` header.
    pub fn from_status(status: u16, retry_after: Option<&str>) -> Self {
        match status {
            401 => Self::InvalidCredentials,
            429 => Self::TooManyAttempts {
                retry_after_seconds: retry_after.and_then(|raw| raw.trim().parse().ok()),
            },
            400 | 422 => Self::Rejected,
            502..=504 => Self::Unreachable,
            _ => Self::Unexpected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_failed_answers() {
        assert_eq!(
            AuthError::from_status(401, None),
            AuthError::InvalidCredentials
        );
        assert_eq!(
            AuthError::from_status(429, Some("42")),
            AuthError::TooManyAttempts {
                retry_after_seconds: Some(42)
            }
        );
        assert_eq!(
            AuthError::from_status(429, Some("soon")),
            AuthError::TooManyAttempts {
                retry_after_seconds: None
            }
        );
        assert_eq!(AuthError::from_status(422, None), AuthError::Rejected);
        assert_eq!(AuthError::from_status(502, None), AuthError::Unreachable);
        assert_eq!(AuthError::from_status(500, None), AuthError::Unexpected);
    }
}
