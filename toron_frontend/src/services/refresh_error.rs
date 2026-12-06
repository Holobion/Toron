/// Why the session could not be refreshed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefreshError {
    /// The backend refused the refresh cookie (expired, revoked or missing): sign in again.
    Expired,
    /// The backend could not be reached or failed: keep the session and retry later.
    Unavailable,
}

impl RefreshError {
    /// Classifies a failed refresh answer from its HTTP `status`. Only `401` ends the session,
    /// so being offline or a server error never signs the user out.
    pub fn from_status(status: u16) -> Self {
        match status {
            401 => Self::Expired,
            _ => Self::Unavailable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_refusal_ends_the_session() {
        assert_eq!(RefreshError::from_status(401), RefreshError::Expired);
        for status in [0, 429, 500, 502, 503, 504] {
            assert_eq!(RefreshError::from_status(status), RefreshError::Unavailable);
        }
    }
}
