//! Typed configuration read from the environment at startup.

mod database_url;
mod error;
mod log_filter;
mod port;

pub use database_url::DatabaseUrl;
pub use error::ConfigError;
pub use log_filter::LogFilter;
pub use port::Port;

/// Settings the backend needs to start, parsed and validated from the environment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub database_url: DatabaseUrl,
    pub port: Port,
    pub log_filter: LogFilter,
}

impl Config {
    /// Reads the configuration from the process environment.
    ///
    /// Returns the first [`ConfigError`] found: a missing `DATABASE_URL` or an invalid value.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Reads the configuration through `lookup`, which returns the value of a variable by name.
    /// Unset and blank variables are treated alike: required ones fail, others take their default.
    ///
    /// Returns the first [`ConfigError`] found: a missing `DATABASE_URL` or an invalid value.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let read = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());

        let database_url = read("DATABASE_URL").ok_or(ConfigError::Missing {
            name: "DATABASE_URL",
        })?;
        let port = read("PORT").map_or(Ok(Port::DEFAULT), |raw| Port::parse(&raw))?;
        let log_filter = LogFilter::parse(&read("RUST_LOG").unwrap_or(LogFilter::DEFAULT.into()))?;

        Ok(Self {
            database_url: DatabaseUrl::parse(&database_url)?,
            port,
            log_filter,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const URL: &str = "postgres://postgres:postgres@localhost:5432/toron";

    fn parse(variables: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let variables: HashMap<String, String> = variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        Config::from_lookup(|name| variables.get(name).cloned())
    }

    #[test]
    fn uses_defaults_for_optional_variables() {
        let config = parse(&[("DATABASE_URL", URL)]).expect("valid config");
        assert_eq!(config.database_url.expose(), URL);
        assert_eq!(config.port, Port::DEFAULT);
        assert_eq!(config.log_filter.as_str(), "info");
    }

    #[test]
    fn reads_every_variable() {
        let config = parse(&[
            ("DATABASE_URL", URL),
            ("PORT", "4000"),
            ("RUST_LOG", "debug"),
        ])
        .expect("valid config");
        assert_eq!(config.port.get(), 4000);
        assert_eq!(config.log_filter.as_str(), "debug");
    }

    #[test]
    fn requires_a_database_url() {
        assert_eq!(
            parse(&[("PORT", "4000")]),
            Err(ConfigError::Missing {
                name: "DATABASE_URL"
            })
        );
        assert_eq!(
            parse(&[("DATABASE_URL", "  ")]),
            Err(ConfigError::Missing {
                name: "DATABASE_URL"
            })
        );
    }

    #[test]
    fn treats_a_blank_optional_variable_as_unset() {
        let config = parse(&[("DATABASE_URL", URL), ("PORT", " ")]).expect("valid config");
        assert_eq!(config.port, Port::DEFAULT);
    }

    #[test]
    fn fails_fast_on_invalid_values() {
        assert!(matches!(
            parse(&[("DATABASE_URL", URL), ("PORT", "eighty")]),
            Err(ConfigError::InvalidPort { .. })
        ));
        assert!(matches!(
            parse(&[("DATABASE_URL", URL), ("RUST_LOG", "a=b=c")]),
            Err(ConfigError::InvalidLogFilter { .. })
        ));
        assert_eq!(
            parse(&[("DATABASE_URL", "sqlite://toron.db")]),
            Err(ConfigError::InvalidDatabaseUrl)
        );
    }
}
