use std::fmt;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ed25519_dalek::{
    SigningKey,
    pkcs8::{DecodePrivateKey, EncodePrivateKey, spki::der::pem::LineEnding},
};
use jsonwebtoken::{DecodingKey, EncodingKey};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use super::{
    KeyError,
    jwks::{Curve, KeyAlgorithm, KeyType, KeyUse, PublicJwk},
};
use crate::config::SigningKeySource;

/// The Ed25519 key pair that signs and verifies access tokens, with its public JWK.
/// Its `Debug` output only shows the key id.
#[derive(Clone)]
pub struct TokenKey {
    encoding: EncodingKey,
    decoding: DecodingKey,
    jwk: PublicJwk,
}

impl TokenKey {
    /// Loads the key described by `source`.
    ///
    /// Returns [`KeyError::Unreadable`] when the file cannot be read, and
    /// [`KeyError::InvalidPem`] when the content is not an Ed25519 PKCS#8 PEM key.
    pub fn load(source: &SigningKeySource) -> Result<Self, KeyError> {
        match source {
            SigningKeySource::Inline(pem) => Self::from_pem(pem),
            SigningKeySource::File(path) => {
                let pem = Zeroizing::new(std::fs::read_to_string(path).map_err(|error| {
                    KeyError::Unreadable {
                        path: path.clone(),
                        reason: error.to_string(),
                    }
                })?);
                Self::from_pem(&pem)
            }
        }
    }

    /// Builds the key from an Ed25519 private key in PKCS#8 PEM format.
    ///
    /// Returns [`KeyError::InvalidPem`] when `pem` is not such a key.
    pub fn from_pem(pem: &str) -> Result<Self, KeyError> {
        let signing_key =
            SigningKey::from_pkcs8_pem(pem.trim()).map_err(|_| KeyError::InvalidPem)?;
        Self::from_signing_key(&signing_key)
    }

    /// Generates a new random key, for tests and development.
    ///
    /// Returns [`KeyError::Randomness`] when the system has no random source.
    pub fn generate() -> Result<Self, KeyError> {
        Self::from_signing_key(&random_signing_key()?)
    }

    fn from_signing_key(signing_key: &SigningKey) -> Result<Self, KeyError> {
        let der = signing_key
            .to_pkcs8_der()
            .map_err(|_| KeyError::InvalidPem)?;
        let x = URL_SAFE_NO_PAD.encode(signing_key.verifying_key().as_bytes());
        let decoding = DecodingKey::from_ed_components(&x).map_err(|_| KeyError::InvalidPem)?;
        Ok(Self {
            encoding: EncodingKey::from_ed_der(der.as_bytes()),
            decoding,
            jwk: PublicJwk {
                kty: KeyType::OctetKeyPair,
                crv: Curve::Ed25519,
                kid: thumbprint(&x),
                x,
                alg: KeyAlgorithm::EdDSA,
                key_use: KeyUse::Signature,
            },
        })
    }

    /// Returns the key id, set in the header of every token this key signs.
    pub fn key_id(&self) -> &str {
        &self.jwk.kid
    }

    /// Returns the public key as a JSON Web Key.
    pub fn public_jwk(&self) -> &PublicJwk {
        &self.jwk
    }

    /// Returns the private key in the form `jsonwebtoken` signs with.
    pub fn encoding_key(&self) -> &EncodingKey {
        &self.encoding
    }

    /// Returns the public key in the form `jsonwebtoken` verifies with.
    pub fn decoding_key(&self) -> &DecodingKey {
        &self.decoding
    }
}

impl fmt::Debug for TokenKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TokenKey")
            .field("kid", &self.jwk.kid)
            .finish_non_exhaustive()
    }
}

/// Generates a new random Ed25519 private key, as PKCS#8 PEM text.
///
/// Returns [`KeyError::Randomness`] when the system has no random source.
pub fn generate_private_key_pem() -> Result<Zeroizing<String>, KeyError> {
    random_signing_key()?
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|_| KeyError::InvalidPem)
}

fn random_signing_key() -> Result<SigningKey, KeyError> {
    let mut secret = Zeroizing::new([0_u8; 32]);
    getrandom::fill(secret.as_mut()).map_err(|error| KeyError::Randomness(error.to_string()))?;
    Ok(SigningKey::from_bytes(&secret))
}

/// RFC 7638 thumbprint of an Ed25519 public key `x`: stable for a key, so it serves as `kid`.
fn thumbprint(x: &str) -> String {
    let canonical = format!(r#"{{"crv":"Ed25519","kty":"OKP","x":"{x}"}}"#);
    URL_SAFE_NO_PAD.encode(Sha256::digest(canonical.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 8037 appendix A.1 key, whose RFC 7638 thumbprint is given in appendix A.3.
    const RFC_8037_PEM: &str = "-----BEGIN PRIVATE KEY-----
MC4CAQAwBQYDK2VwBCIEIJ1hsZ3v/VpguoRK9JLsLMREScVpezJpGXA7rAMcrn9g
-----END PRIVATE KEY-----";

    #[test]
    fn derives_the_public_key_and_thumbprint_of_rfc_8037() {
        let key = TokenKey::from_pem(RFC_8037_PEM).expect("valid key");
        assert_eq!(
            key.public_jwk().x,
            "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo"
        );
        assert_eq!(key.key_id(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
    }

    #[test]
    fn generated_pem_loads_back_to_the_same_key() {
        let pem = generate_private_key_pem().expect("pem");
        let first = TokenKey::from_pem(&pem).expect("valid key");
        let second = TokenKey::load(&SigningKeySource::Inline(pem.to_string())).expect("valid");
        assert_eq!(first.public_jwk(), second.public_jwk());
        assert_ne!(
            first.key_id(),
            TokenKey::generate().expect("key").key_id(),
            "each generated key is new"
        );
    }

    #[test]
    fn rejects_text_that_is_not_an_ed25519_key() {
        for pem in [
            "",
            "not a key",
            "-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----",
        ] {
            assert!(matches!(TokenKey::from_pem(pem), Err(KeyError::InvalidPem)));
        }
    }

    #[test]
    fn reports_an_unreadable_file_without_its_content() {
        let source = SigningKeySource::File("/nonexistent/toron/key.pem".into());
        let error = TokenKey::load(&source).expect_err("missing file");
        assert!(matches!(error, KeyError::Unreadable { .. }));
        assert!(error.to_string().contains("/nonexistent/toron/key.pem"));
    }

    #[test]
    fn debug_output_shows_only_the_key_id() {
        let key = TokenKey::from_pem(RFC_8037_PEM).expect("valid key");
        assert_eq!(
            format!("{key:?}"),
            "TokenKey { kid: \"kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k\", .. }"
        );
    }
}
