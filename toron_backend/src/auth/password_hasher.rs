use std::fmt;

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};
use thiserror::Error;

use crate::domain::Password;

/// Reason a password could not be hashed, or a stored hash is unusable.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum HashError {
    #[error("password hashing failed: {0}")]
    Hashing(String),
    #[error("the stored password hash is not an Argon2 PHC string")]
    InvalidDigest,
}

/// An Argon2 password hash in PHC string format (`$argon2id$v=19$m=…`), as stored.
/// Its `Debug` output hides it.
#[derive(Clone, Eq, PartialEq)]
pub struct PasswordDigest(String);

impl PasswordDigest {
    /// Builds a digest from a stored PHC string.
    ///
    /// Returns [`HashError::InvalidDigest`] when `raw` is not an Argon2 PHC string.
    pub fn parse(raw: &str) -> Result<Self, HashError> {
        let hash = PasswordHash::new(raw).map_err(|_| HashError::InvalidDigest)?;
        if hash.algorithm.as_str().starts_with("argon2") {
            Ok(Self(raw.to_owned()))
        } else {
            Err(HashError::InvalidDigest)
        }
    }

    /// Returns the PHC string, to be stored.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PasswordDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PasswordDigest(<redacted>)")
    }
}

/// Hashes and verifies passwords with Argon2id. CPU heavy: call it from a blocking task.
#[derive(Clone)]
pub struct PasswordHasher {
    argon2: Argon2<'static>,
    /// Hash of a random password, verified when an account does not exist so that both cases
    /// take the same time.
    decoy: PasswordDigest,
}

impl PasswordHasher {
    /// Argon2id with the OWASP recommended cost (19 MiB, 2 passes, 1 lane).
    ///
    /// Returns [`HashError::Hashing`] when the decoy hash cannot be computed.
    pub fn recommended() -> Result<Self, HashError> {
        Self::with_params(Params::DEFAULT)
    }

    /// Argon2id with the lowest cost, so tests run fast. Never use it in production.
    ///
    /// Returns [`HashError::Hashing`] when the decoy hash cannot be computed.
    pub fn fast_for_tests() -> Result<Self, HashError> {
        let params = Params::new(Params::MIN_M_COST, Params::MIN_T_COST, 1, None)
            .map_err(|error| HashError::Hashing(error.to_string()))?;
        Self::with_params(params)
    }

    fn with_params(params: Params) -> Result<Self, HashError> {
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut decoy_password = [0_u8; 32];
        getrandom::fill(&mut decoy_password)
            .map_err(|error| HashError::Hashing(error.to_string()))?;
        let decoy = hash_with(&argon2, &decoy_password)?;
        Ok(Self { argon2, decoy })
    }

    /// Hashes `password` with a new random salt.
    ///
    /// Returns [`HashError::Hashing`] when Argon2 fails.
    pub fn hash(&self, password: &Password) -> Result<PasswordDigest, HashError> {
        hash_with(&self.argon2, password.expose())
    }

    /// Checks `password` against `digest`. With no digest (unknown account), a decoy hash is
    /// verified instead and the answer is `false`, so the timing does not reveal the difference.
    pub fn verify(&self, password: &Password, digest: Option<&PasswordDigest>) -> bool {
        let matches = |digest: &PasswordDigest| {
            self.argon2
                .verify_password(password.expose(), digest.as_str())
                .is_ok()
        };
        match digest {
            Some(digest) => matches(digest),
            None => {
                let _ = matches(&self.decoy);
                false
            }
        }
    }
}

fn hash_with(argon2: &Argon2<'_>, password: &[u8]) -> Result<PasswordDigest, HashError> {
    argon2
        .hash_password(password)
        .map(|hash| PasswordDigest(hash.to_string()))
        .map_err(|error| HashError::Hashing(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn password(raw: &str) -> Password {
        Password::parse_existing(raw).expect("password")
    }

    #[test]
    fn verifies_the_right_password_only() {
        let hasher = PasswordHasher::fast_for_tests().expect("hasher");
        let digest = hasher
            .hash(&password("correct horse battery"))
            .expect("hash");

        assert!(digest.as_str().starts_with("$argon2id$v=19$"));
        assert!(hasher.verify(&password("correct horse battery"), Some(&digest)));
        assert!(!hasher.verify(&password("correct horse battery!"), Some(&digest)));
        assert!(!hasher.verify(&password("correct horse battery"), None));
    }

    #[test]
    fn salts_every_hash() {
        let hasher = PasswordHasher::fast_for_tests().expect("hasher");
        let secret = password("same password");
        assert_ne!(
            hasher.hash(&secret).expect("hash"),
            hasher.hash(&secret).expect("hash")
        );
    }

    #[test]
    fn parses_only_argon2_phc_strings() {
        let hasher = PasswordHasher::fast_for_tests().expect("hasher");
        let digest = hasher.hash(&password("a password")).expect("hash");
        assert_eq!(PasswordDigest::parse(digest.as_str()), Ok(digest.clone()));
        assert_eq!(
            PasswordDigest::parse("plain text"),
            Err(HashError::InvalidDigest)
        );
        assert_eq!(format!("{digest:?}"), "PasswordDigest(<redacted>)");
    }
}
