use std::fmt;

/// A short-lived bearer token proving who the user is to the backend.
/// It lives in memory only and its `Debug` output is redacted, so it never reaches logs or storage.
#[derive(Clone, Eq, PartialEq)]
pub struct AccessToken(String);

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "the sync connection is wired in the browser build only"
    )
)]
impl AccessToken {
    /// Wraps the token text returned by the backend.
    pub fn new(token: String) -> Self {
        Self(token)
    }

    /// Returns the value of the `Authorization` header carrying this token.
    pub fn authorization_header(&self) -> String {
        format!("Bearer {}", self.0)
    }

    /// Returns the token text, for the PowerSync service, which takes it as a bearer token.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Returns whether the token is still valid `margin_seconds` after `now_seconds` (seconds
    /// since the Unix epoch). A token whose expiry cannot be read counts as expired.
    pub fn is_valid_for(&self, now_seconds: u64, margin_seconds: u64) -> bool {
        self.expires_at_seconds()
            .is_some_and(|expires_at| expires_at > now_seconds.saturating_add(margin_seconds))
    }

    /// Reads the `exp` claim (seconds since the Unix epoch) without verifying the signature: only
    /// the backend and PowerSync verify tokens, this is a hint to refresh before it expires.
    ///
    /// Returns `None` when the token is not a JWT with a numeric `exp`.
    pub fn expires_at_seconds(&self) -> Option<u64> {
        let payload = self.0.split('.').nth(1)?;
        let bytes = decode_base64url(payload)?;
        let claims: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        claims.get("exp")?.as_u64()
    }
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "the sync connection is wired in the browser build only"
    )
)]
fn decode_base64url(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0u32, 0u32);
    for character in text.trim_end_matches('=').bytes() {
        let value = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(bytes)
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
    fn reads_the_expiry_of_a_jwt_without_trusting_it() {
        // header {"alg":"EdDSA"}, payload {"sub":"u","exp":1769851800}
        let token = AccessToken::new(
            "eyJhbGciOiJFZERTQSJ9.eyJzdWIiOiJ1IiwiZXhwIjoxNzY5ODUxODAwfQ.c2ln".to_owned(),
        );
        assert_eq!(token.expires_at_seconds(), Some(1_769_851_800));
        for garbage in ["", "abc", "a.b.c", "a.!!!.c", "a.e30.c"] {
            assert_eq!(
                AccessToken::new(garbage.to_owned()).expires_at_seconds(),
                None,
                "{garbage}"
            );
        }
    }

    #[test]
    fn tells_whether_a_token_is_still_good_for_a_while() {
        let token = AccessToken::new(
            "eyJhbGciOiJFZERTQSJ9.eyJzdWIiOiJ1IiwiZXhwIjoxNzY5ODUxODAwfQ.c2ln".to_owned(),
        );
        assert!(token.is_valid_for(1_769_851_000, 60));
        assert!(!token.is_valid_for(1_769_851_750, 60));
        assert!(!token.is_valid_for(1_769_851_800, 0));
        assert!(!AccessToken::new("opaque".to_owned()).is_valid_for(0, 0));
    }

    #[test]
    fn debug_output_is_redacted_but_the_header_carries_the_token() {
        let token = AccessToken::new("abc.def.ghi".to_owned());
        assert_eq!(format!("{token:?}"), "AccessToken(<redacted>)");
        assert_eq!(token.authorization_header(), "Bearer abc.def.ghi");
    }
}
