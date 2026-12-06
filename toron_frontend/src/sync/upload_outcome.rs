use std::fmt;

/// What to do with a change after the backend answered (or did not).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UploadOutcome {
    /// The change is on the server: drop it from the queue.
    Uploaded,
    /// The access token was refused: refresh it and try again.
    Unauthorized,
    /// The server or the network failed: keep the change and retry later.
    RetryLater,
    /// The server refused the change for good: record the failure and drop it from the queue,
    /// so it does not block the changes behind it.
    Refused(RefusalKind),
}

/// Why the backend refused a change for good.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusalKind {
    /// The change breaks a validation rule (`400`, `422`).
    Invalid,
    /// The record does not exist or is not the user's (`404`, `403`).
    Missing,
    /// The record conflicts with the server's (`409`: for example, it was deleted there).
    Conflict,
    /// Any other `4xx` answer.
    Other,
}

impl RefusalKind {
    /// Returns the short name recorded with the failure.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Missing => "missing",
            Self::Conflict => "conflict",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for RefusalKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl UploadOutcome {
    /// Classifies the HTTP `status` the backend answered with.
    pub fn from_status(status: u16) -> Self {
        match status {
            200..=299 => Self::Uploaded,
            401 => Self::Unauthorized,
            408 | 425 | 429 | 500..=599 => Self::RetryLater,
            400 | 422 => Self::Refused(RefusalKind::Invalid),
            403 | 404 => Self::Refused(RefusalKind::Missing),
            409 => Self::Refused(RefusalKind::Conflict),
            400..=499 => Self::Refused(RefusalKind::Other),
            _ => Self::RetryLater,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_answers() {
        assert_eq!(UploadOutcome::from_status(200), UploadOutcome::Uploaded);
        assert_eq!(UploadOutcome::from_status(204), UploadOutcome::Uploaded);
        assert_eq!(UploadOutcome::from_status(401), UploadOutcome::Unauthorized);
        for status in [0, 408, 429, 500, 502, 503, 504] {
            assert_eq!(
                UploadOutcome::from_status(status),
                UploadOutcome::RetryLater,
                "{status}"
            );
        }
        assert_eq!(
            UploadOutcome::from_status(422),
            UploadOutcome::Refused(RefusalKind::Invalid)
        );
        assert_eq!(
            UploadOutcome::from_status(404),
            UploadOutcome::Refused(RefusalKind::Missing)
        );
        assert_eq!(
            UploadOutcome::from_status(409),
            UploadOutcome::Refused(RefusalKind::Conflict)
        );
        assert_eq!(
            UploadOutcome::from_status(418),
            UploadOutcome::Refused(RefusalKind::Other)
        );
    }
}
