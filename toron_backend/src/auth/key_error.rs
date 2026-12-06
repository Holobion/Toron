use std::path::PathBuf;

use thiserror::Error;

/// Reason the token signing key could not be loaded or generated.
/// Messages never contain key material.
#[derive(Debug, Error)]
pub enum KeyError {
    #[error("cannot read the signing key file {path:?}: {reason}")]
    Unreadable { path: PathBuf, reason: String },
    #[error("the signing key is not an Ed25519 private key in PKCS#8 PEM format")]
    InvalidPem,
    #[error("the operating system could not provide random bytes: {0}")]
    Randomness(String),
}
