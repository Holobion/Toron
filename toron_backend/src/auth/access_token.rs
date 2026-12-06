use std::{collections::HashSet, fmt, sync::Arc, time::Duration};

use jsonwebtoken::{Algorithm, Header, Validation, errors::ErrorKind};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::TokenKey;
use crate::{
    config::{AccessTokenTtl, TokenAudience},
    domain::{Timestamp, UserId},
};

/// Reason an access token could not be issued or is not valid.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum TokenError {
    #[error("the token is malformed")]
    Malformed,
    #[error("the token was signed by an unknown key")]
    UnknownKey,
    #[error("the token signature is invalid")]
    BadSignature,
    #[error("the token is for another audience")]
    WrongAudience,
    #[error("the token has expired")]
    Expired,
    #[error("the token could not be signed: {0}")]
    Signing(String),
}

/// Claims of an access token, as PowerSync expects them: `sub` is the user id.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct AccessClaims {
    pub sub: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
}

/// A signed access token and when it expires. Its `Debug` output hides the token.
#[derive(Clone, Eq, PartialEq)]
pub struct AccessToken {
    token: String,
    pub user_id: UserId,
    pub expires_in: Duration,
}

impl AccessToken {
    /// Returns the compact JWT, to be sent to the client.
    pub fn expose(&self) -> &str {
        &self.token
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccessToken")
            .field("user_id", &self.user_id)
            .field("expires_in", &self.expires_in)
            .finish_non_exhaustive()
    }
}

/// Signs and verifies short-lived access tokens (EdDSA JWTs) for one audience.
#[derive(Clone, Debug)]
pub struct TokenIssuer {
    key: Arc<TokenKey>,
    audience: TokenAudience,
    ttl: AccessTokenTtl,
}

impl TokenIssuer {
    pub fn new(key: Arc<TokenKey>, audience: TokenAudience, ttl: AccessTokenTtl) -> Self {
        Self { key, audience, ttl }
    }

    /// Issues a token for `user_id`, valid from `now` for the configured lifetime.
    ///
    /// Returns [`TokenError::Signing`] when signing fails.
    pub fn issue(&self, user_id: UserId, now: Timestamp) -> Result<AccessToken, TokenError> {
        let issued_at = unix_seconds(now);
        let lifetime = self.ttl.get();
        let claims = AccessClaims {
            sub: user_id.to_string(),
            aud: self.audience.as_str().to_owned(),
            iat: issued_at,
            exp: issued_at.saturating_add(i64::try_from(lifetime.as_secs()).unwrap_or(i64::MAX)),
        };
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(self.key.key_id().to_owned());
        let token = jsonwebtoken::encode(&header, &claims, self.key.encoding_key())
            .map_err(|error| TokenError::Signing(error.to_string()))?;
        Ok(AccessToken {
            token,
            user_id,
            expires_in: lifetime,
        })
    }

    /// Checks the signature, key id, audience and expiry of `token` at `now`, and returns the
    /// user it was issued to.
    ///
    /// Returns the [`TokenError`] describing the first problem found.
    pub fn verify(&self, token: &str, now: Timestamp) -> Result<UserId, TokenError> {
        let header = jsonwebtoken::decode_header(token).map_err(|_| TokenError::Malformed)?;
        if header.alg != Algorithm::EdDSA {
            return Err(TokenError::Malformed);
        }
        if header.kid.as_deref() != Some(self.key.key_id()) {
            return Err(TokenError::UnknownKey);
        }
        let claims = jsonwebtoken::decode::<AccessClaims>(
            token,
            self.key.decoding_key(),
            &self.validation(),
        )
        .map_err(|error| match error.kind() {
            ErrorKind::InvalidSignature => TokenError::BadSignature,
            ErrorKind::InvalidAudience => TokenError::WrongAudience,
            _ => TokenError::Malformed,
        })?
        .claims;
        if claims.exp <= unix_seconds(now) {
            return Err(TokenError::Expired);
        }
        UserId::parse(&claims.sub).map_err(|_| TokenError::Malformed)
    }

    /// Signature and audience checks; the expiry is checked against the injected clock instead.
    fn validation(&self) -> Validation {
        let mut validation = Validation::new(Algorithm::EdDSA);
        validation.set_audience(&[self.audience.as_str()]);
        validation.validate_exp = false;
        validation.leeway = 0;
        validation.required_spec_claims = ["sub", "aud", "iat", "exp"]
            .into_iter()
            .map(str::to_owned)
            .collect::<HashSet<_>>();
        validation
    }
}

fn unix_seconds(instant: Timestamp) -> i64 {
    instant.as_datetime().timestamp()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-03-01T12:00:00Z";

    fn at(raw: &str) -> Timestamp {
        Timestamp::parse(raw).expect("timestamp")
    }

    fn issuer(key: Arc<TokenKey>, audience: &str) -> TokenIssuer {
        TokenIssuer::new(
            key,
            TokenAudience::parse(audience).expect("audience"),
            AccessTokenTtl::DEFAULT,
        )
    }

    fn new_key() -> Arc<TokenKey> {
        Arc::new(TokenKey::generate().expect("key"))
    }

    fn user() -> UserId {
        UserId::parse("0f8e4d2c-3b1a-4e5f-8a7b-9c6d5e4f3a21").expect("user")
    }

    #[test]
    fn issues_the_claims_powersync_expects() {
        let key = new_key();
        let token = issuer(key.clone(), "toron")
            .issue(user(), at(NOW))
            .expect("token");

        let header = jsonwebtoken::decode_header(token.expose()).expect("header");
        assert_eq!(header.alg, Algorithm::EdDSA);
        assert_eq!(header.kid.as_deref(), Some(key.key_id()));
        let claims = jsonwebtoken::dangerous::insecure_decode::<AccessClaims>(token.expose())
            .expect("claims")
            .claims;
        let iat = at(NOW).as_datetime().timestamp();
        assert_eq!(
            claims,
            AccessClaims {
                sub: user().to_string(),
                aud: "toron".into(),
                iat,
                exp: iat + 900,
            }
        );
        assert_eq!(token.expires_in, Duration::from_secs(900));
        assert!(!format!("{token:?}").contains(token.expose()));
    }

    #[test]
    fn verifies_its_own_token_until_it_expires() {
        let issuer = issuer(new_key(), "toron");
        let token = issuer.issue(user(), at(NOW)).expect("token");

        assert_eq!(
            issuer.verify(token.expose(), at("2026-03-01T12:14:59Z")),
            Ok(user())
        );
        assert_eq!(
            issuer.verify(token.expose(), at("2026-03-01T12:15:00Z")),
            Err(TokenError::Expired)
        );
    }

    #[test]
    fn rejects_foreign_tampered_and_malformed_tokens() {
        let key = new_key();
        let ours = issuer(key.clone(), "toron");
        let token = ours.issue(user(), at(NOW)).expect("token");

        let other_audience = issuer(key, "elsewhere");
        assert_eq!(
            other_audience.verify(token.expose(), at(NOW)),
            Err(TokenError::WrongAudience)
        );
        let foreign = issuer(new_key(), "toron")
            .issue(user(), at(NOW))
            .expect("token");
        assert_eq!(
            ours.verify(foreign.expose(), at(NOW)),
            Err(TokenError::UnknownKey)
        );
        let (unsigned, _) = token.expose().rsplit_once('.').expect("three parts");
        let tampered = format!("{unsigned}.{}", "A".repeat(86));
        assert_eq!(
            ours.verify(&tampered, at(NOW)),
            Err(TokenError::BadSignature)
        );
        for garbage in ["", "abc", "a.b.c"] {
            assert_eq!(ours.verify(garbage, at(NOW)), Err(TokenError::Malformed));
        }
    }
}
