use std::fmt;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use thiserror::Error;
use zeroize::Zeroizing;

use super::KeyError;

/// Random bytes in a refresh token.
const TOKEN_BYTES: usize = 32;
/// Length of a refresh token once encoded in unpadded base64url.
const ENCODED_LENGTH: usize = 43;
/// Length of a SHA-256 digest, in bytes.
pub const DIGEST_BYTES: usize = 32;

/// The text is not a refresh token issued by this server.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("malformed refresh token")]
pub struct MalformedRefreshToken;

/// A long-lived, single-use secret that obtains new access tokens. Only its SHA-256
/// [`RefreshTokenDigest`] is stored; the token itself is zeroized on drop and never shown by
/// `Debug`.
#[derive(Clone, Eq, PartialEq)]
pub struct RefreshToken(Zeroizing<String>);

impl RefreshToken {
    /// Generates a token from 256 random bits.
    ///
    /// Returns [`KeyError::Randomness`] when the system has no random source.
    pub fn generate() -> Result<Self, KeyError> {
        let mut bytes = Zeroizing::new([0u8; TOKEN_BYTES]);
        getrandom::fill(bytes.as_mut()).map_err(|error| KeyError::Randomness(error.to_string()))?;
        Ok(Self(Zeroizing::new(URL_SAFE_NO_PAD.encode(bytes.as_ref()))))
    }

    /// Reads a token sent back by a client.
    ///
    /// Returns [`MalformedRefreshToken`] unless `raw` is 43 base64url characters.
    pub fn parse(raw: &str) -> Result<Self, MalformedRefreshToken> {
        let well_formed = raw.len() == ENCODED_LENGTH
            && raw
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        if well_formed {
            Ok(Self(Zeroizing::new(raw.to_owned())))
        } else {
            Err(MalformedRefreshToken)
        }
    }

    /// Returns the token text, to be sent to the client.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Returns the SHA-256 digest under which the token is stored.
    pub fn digest(&self) -> RefreshTokenDigest {
        RefreshTokenDigest(Sha256::digest(self.0.as_bytes()).into())
    }
}

impl fmt::Debug for RefreshToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RefreshToken(<redacted>)")
    }
}

/// SHA-256 digest of a [`RefreshToken`]: what the database keeps, so a leaked table cannot be
/// replayed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RefreshTokenDigest([u8; DIGEST_BYTES]);

impl RefreshTokenDigest {
    /// Rebuilds a digest read from storage; `None` unless `bytes` has [`DIGEST_BYTES`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    /// Returns the digest bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_parse_back_and_differ() {
        let first = RefreshToken::generate().expect("token");
        let second = RefreshToken::generate().expect("token");
        assert_ne!(first, second);
        assert_eq!(
            RefreshToken::parse(first.expose()).expect("parses"),
            first.clone()
        );
        assert_eq!(
            first.digest(),
            RefreshToken::parse(first.expose())
                .expect("parses")
                .digest()
        );
        assert_ne!(first.digest(), second.digest());
    }

    #[test]
    fn rejects_other_text() {
        for raw in [
            "",
            "short",
            &"a".repeat(44),
            &format!("{}=", "a".repeat(42)),
        ] {
            assert_eq!(
                RefreshToken::parse(raw),
                Err(MalformedRefreshToken),
                "{raw}"
            );
        }
    }

    #[test]
    fn debug_output_is_redacted() {
        let token = RefreshToken::generate().expect("token");
        assert_eq!(format!("{token:?}"), "RefreshToken(<redacted>)");
    }

    #[test]
    fn digest_round_trips_through_bytes() {
        let digest = RefreshToken::generate().expect("token").digest();
        assert_eq!(
            RefreshTokenDigest::from_bytes(digest.as_bytes()),
            Some(digest)
        );
        assert_eq!(RefreshTokenDigest::from_bytes(&[0; 31]), None);
    }
}
