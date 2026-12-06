use serde::{Deserialize, Serialize};

/// Longest accepted email address, in characters (the backend limit).
pub const MAX_EMAIL_LENGTH: usize = 254;

/// Reason a raw value is not a valid [`EmailAddress`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmailError {
    Empty,
    TooLong { max: usize },
    Malformed,
}

/// Email address of an account: trimmed and lowercased, checked as `local@domain.tld`
/// like the backend does, so the form catches mistakes before sending them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Builds an [`EmailAddress`] from user input.
    ///
    /// Returns [`EmailError`] when `raw` is empty, too long or not shaped like an address.
    pub fn parse(raw: &str) -> Result<Self, EmailError> {
        let normalized = raw.trim().to_lowercase();
        if normalized.is_empty() {
            return Err(EmailError::Empty);
        }
        if normalized.chars().count() > MAX_EMAIL_LENGTH {
            return Err(EmailError::TooLong {
                max: MAX_EMAIL_LENGTH,
            });
        }
        let (local, domain) = normalized.split_once('@').ok_or(EmailError::Malformed)?;
        let domain_labels: Vec<&str> = domain.split('.').collect();
        let valid = !local.is_empty()
            && local.chars().count() <= 64
            && !domain.contains('@')
            && domain_labels.len() >= 2
            && domain_labels.iter().all(|label| !label.is_empty())
            && !normalized
                .chars()
                .any(|c| c.is_whitespace() || c.is_control());
        if valid {
            Ok(Self(normalized))
        } else {
            Err(EmailError::Malformed)
        }
    }

    /// Returns the normalized address.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for EmailAddress {
    type Error = String;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw).map_err(|_| "expected an email address".to_owned())
    }
}

impl From<EmailAddress> for String {
    fn from(email: EmailAddress) -> Self {
        email.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_lowercases() {
        let email = EmailAddress::parse("  Ada@Example.ORG ").expect("valid");
        assert_eq!(email.as_str(), "ada@example.org");
    }

    #[test]
    fn rejects_empty_long_and_malformed_addresses() {
        assert_eq!(EmailAddress::parse("  "), Err(EmailError::Empty));
        let long = format!("{}@example.org", "a".repeat(250));
        assert_eq!(
            EmailAddress::parse(&long),
            Err(EmailError::TooLong {
                max: MAX_EMAIL_LENGTH
            })
        );
        for raw in [
            "ada",
            "@example.org",
            "ada@example",
            "ada@@x.org",
            "a da@x.org",
        ] {
            assert_eq!(
                EmailAddress::parse(raw),
                Err(EmailError::Malformed),
                "{raw}"
            );
        }
    }
}
