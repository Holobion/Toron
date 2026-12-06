use std::fmt;

/// A short-lived bearer token proving who the user is to the backend.
/// It lives in memory only and its `Debug` output is redacted, so it never reaches logs or storage.
#[derive(Clone, Eq, PartialEq)]
pub struct AccessToken(String);

impl AccessToken {
    /// Wraps the token text returned by the backend.
    pub fn new(token: String) -> Self {
        Self(token)
    }

    /// Returns the value of the `Authorization` header carrying this token.
    #[allow(dead_code, reason = "used by the sync API calls of Phase 4")]
    pub fn authorization_header(&self) -> String {
        format!("Bearer {}", self.0)
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AccessToken(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_is_redacted_but_the_header_carries_the_token() {
        let token = AccessToken::new("abc.def.ghi".to_owned());
        assert_eq!(format!("{token:?}"), "AccessToken(<redacted>)");
        assert_eq!(token.authorization_header(), "Bearer abc.def.ghi");
    }
}
