use std::fmt;

use thiserror::Error;

/// Longest accepted email address, in characters (RFC 5321 path limit).
pub const MAX_EMAIL_LENGTH: usize = 254;
const MAX_LOCAL_PART_LENGTH: usize = 64;

/// Reason a raw value is not a valid email address.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum EmailError {
    #[error("must not be empty")]
    Empty,
    #[error("must be at most {MAX_EMAIL_LENGTH} characters")]
    TooLong,
    #[error("must be a valid email address")]
    Malformed,
}

/// Email address identifying an account: trimmed and lowercased, so one address maps to one
/// account whatever its case.
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Builds an [`EmailAddress`] from `raw`, trimming it and lowercasing it.
    /// The check is deliberately simple (`local@domain.tld`, no spaces); delivery is not checked.
    ///
    /// Returns [`EmailError`] when `raw` is empty, too long or not shaped like an address.
    pub fn parse(raw: &str) -> Result<Self, EmailError> {
        let normalized = raw.trim().to_lowercase();
        if normalized.is_empty() {
            return Err(EmailError::Empty);
        }
        if normalized.chars().count() > MAX_EMAIL_LENGTH {
            return Err(EmailError::TooLong);
        }
        let (local, domain) = normalized.split_once('@').ok_or(EmailError::Malformed)?;
        let valid = !local.is_empty()
            && local.chars().count() <= MAX_LOCAL_PART_LENGTH
            && !domain.contains('@')
            && is_domain(domain)
            && !normalized
                .chars()
                .any(|character| character.is_whitespace() || character.is_control());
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

/// Whether `domain` has at least two non-empty dot-separated labels.
fn is_domain(domain: &str) -> bool {
    let labels: Vec<&str> = domain.split('.').collect();
    labels.len() >= 2 && labels.iter().all(|label| !label.is_empty())
}

impl fmt::Debug for EmailAddress {
    /// Shows only the domain, so logs never contain a full address.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let domain = self.0.split_once('@').map_or("", |(_, domain)| domain);
        write!(formatter, "EmailAddress(…@{domain})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_lowercases() {
        assert_eq!(
            EmailAddress::parse("  Ada.Lovelace@Example.ORG ")
                .expect("valid")
                .as_str(),
            "ada.lovelace@example.org"
        );
    }

    #[test]
    fn rejects_empty_long_and_malformed_addresses() {
        assert_eq!(EmailAddress::parse("   "), Err(EmailError::Empty));
        let long = format!("{}@example.org", "a".repeat(250));
        assert_eq!(EmailAddress::parse(&long), Err(EmailError::TooLong));
        for raw in [
            "ada",
            "@example.org",
            "ada@",
            "ada@example",
            "ada@example..org",
            "ada@@example.org",
            "a da@example.org",
            "ada@exa\u{7}mple.org",
        ] {
            assert_eq!(
                EmailAddress::parse(raw),
                Err(EmailError::Malformed),
                "{raw}"
            );
        }
        let long_local = format!("{}@example.org", "a".repeat(65));
        assert_eq!(EmailAddress::parse(&long_local), Err(EmailError::Malformed));
    }

    #[test]
    fn debug_output_hides_the_local_part() {
        let email = EmailAddress::parse("ada@example.org").expect("valid");
        assert_eq!(format!("{email:?}"), "EmailAddress(…@example.org)");
    }
}
