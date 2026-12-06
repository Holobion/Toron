use std::{fmt, path::PathBuf};

use super::ConfigError;

/// Where the Ed25519 private key that signs access tokens comes from.
/// Its `Debug` output never shows the key itself.
#[derive(Clone, Eq, PartialEq)]
pub enum SigningKeySource {
    /// A PKCS#8 PEM file, from `JWT_PRIVATE_KEY_FILE` (for example a Docker secret).
    File(PathBuf),
    /// The PKCS#8 PEM text itself, from `JWT_PRIVATE_KEY`.
    Inline(String),
}

impl SigningKeySource {
    /// Builds the source from the values of `JWT_PRIVATE_KEY_FILE` and `JWT_PRIVATE_KEY`;
    /// exactly one of them must be given.
    ///
    /// Returns [`ConfigError::MissingSigningKey`] when neither is given, and
    /// [`ConfigError::AmbiguousSigningKey`] when both are.
    pub fn from_values(file: Option<String>, inline: Option<String>) -> Result<Self, ConfigError> {
        match (file, inline) {
            (Some(path), None) => Ok(Self::File(PathBuf::from(path.trim()))),
            (None, Some(pem)) => Ok(Self::Inline(pem)),
            (None, None) => Err(ConfigError::MissingSigningKey),
            (Some(_), Some(_)) => Err(ConfigError::AmbiguousSigningKey),
        }
    }
}

impl fmt::Debug for SigningKeySource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path) => formatter.debug_tuple("File").field(path).finish(),
            Self::Inline(_) => formatter.write_str("Inline(<redacted>)"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_exactly_one_source() {
        assert_eq!(
            SigningKeySource::from_values(Some(" /run/secrets/key ".into()), None),
            Ok(SigningKeySource::File("/run/secrets/key".into()))
        );
        assert_eq!(
            SigningKeySource::from_values(None, Some("pem".into())),
            Ok(SigningKeySource::Inline("pem".into()))
        );
        assert_eq!(
            SigningKeySource::from_values(None, None),
            Err(ConfigError::MissingSigningKey)
        );
        assert_eq!(
            SigningKeySource::from_values(Some("a".into()), Some("b".into())),
            Err(ConfigError::AmbiguousSigningKey)
        );
    }

    #[test]
    fn debug_output_hides_an_inline_key() {
        let source = SigningKeySource::Inline("-----BEGIN PRIVATE KEY----- secret".into());
        assert!(!format!("{source:?}").contains("secret"));
    }
}
