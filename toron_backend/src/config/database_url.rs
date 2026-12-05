use std::fmt;

use super::ConfigError;

const ACCEPTED_SCHEMES: [&str; 2] = ["postgres://", "postgresql://"];

/// PostgreSQL connection string; its `Debug` output hides the credentials.
#[derive(Clone, Eq, PartialEq)]
pub struct DatabaseUrl(String);

impl DatabaseUrl {
    /// Builds a [`DatabaseUrl`] from `raw`, which must use the `postgres` or `postgresql` scheme
    /// and name a host.
    ///
    /// Returns [`ConfigError::InvalidDatabaseUrl`] otherwise.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        let trimmed = raw.trim();
        let rest = ACCEPTED_SCHEMES
            .iter()
            .find_map(|scheme| trimmed.strip_prefix(scheme))
            .ok_or(ConfigError::InvalidDatabaseUrl)?;
        let authority = rest.split(['/', '?']).next().unwrap_or_default();
        let host = authority.rsplit('@').next().unwrap_or_default();
        if host.is_empty() || host.starts_with(':') {
            return Err(ConfigError::InvalidDatabaseUrl);
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the connection string, credentials included.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DatabaseUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DatabaseUrl(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_both_postgres_schemes() {
        for raw in [
            "postgres://user:secret@localhost:5432/toron",
            "postgresql://db/toron",
        ] {
            assert_eq!(DatabaseUrl::parse(raw).expect("valid").expose(), raw);
        }
    }

    #[test]
    fn rejects_other_schemes_and_missing_hosts() {
        for raw in [
            "mysql://localhost/toron",
            "localhost:5432",
            "postgres://",
            "postgres://user@/toron",
            "postgres://:5432/toron",
        ] {
            assert_eq!(
                DatabaseUrl::parse(raw),
                Err(ConfigError::InvalidDatabaseUrl),
                "{raw}"
            );
        }
    }

    #[test]
    fn debug_output_hides_the_password() {
        let url = DatabaseUrl::parse("postgres://user:secret@localhost/toron").expect("valid");
        assert!(!format!("{url:?}").contains("secret"));
    }
}
