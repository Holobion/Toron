//! Typed configuration read from the environment at startup.

mod auth_settings;
mod database_url;
mod error;
mod log_filter;
mod port;
mod signing_key_source;

pub use auth_settings::{AccessTokenTtl, AuthRateLimit, AuthSettings, TokenAudience};
pub use database_url::DatabaseUrl;
pub use error::ConfigError;
pub use log_filter::LogFilter;
pub use port::Port;
pub use signing_key_source::SigningKeySource;

/// Settings the backend needs to start, parsed and validated from the environment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub database_url: DatabaseUrl,
    pub port: Port,
    pub log_filter: LogFilter,
    pub signing_key: SigningKeySource,
    pub auth: AuthSettings,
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
        let signing_key =
            SigningKeySource::from_values(read("JWT_PRIVATE_KEY_FILE"), read("JWT_PRIVATE_KEY"))?;
        let defaults = AuthSettings::default();
        let auth = AuthSettings {
            audience: read("JWT_AUDIENCE")
                .map_or(Ok(defaults.audience), |raw| TokenAudience::parse(&raw))?,
            access_token_ttl: read("ACCESS_TOKEN_TTL_SECONDS")
                .map_or(Ok(defaults.access_token_ttl), |raw| {
                    AccessTokenTtl::parse(&raw)
                })?,
            rate_limit: read("AUTH_RATE_LIMIT_PER_MINUTE")
                .map_or(Ok(defaults.rate_limit), |raw| AuthRateLimit::parse(&raw))?,
            trust_proxy_headers: read("TRUST_PROXY_HEADERS").map_or(Ok(false), |raw| {
                auth_settings::parse_flag("TRUST_PROXY_HEADERS", &raw)
            })?,
            secure_cookies: read("REFRESH_COOKIE_SECURE").map_or(Ok(true), |raw| {
                auth_settings::parse_flag("REFRESH_COOKIE_SECURE", &raw)
            })?,
        };

        Ok(Self {
            database_url: DatabaseUrl::parse(&database_url)?,
            port,
            log_filter,
            signing_key,
            auth,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const URL: &str = "postgres://postgres:postgres@localhost:5432/toron";
    const KEY_FILE: &str = "/run/secrets/jwt_private_key";

    fn parse(variables: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let variables: HashMap<String, String> = variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        let with_key_file = |name: &str| match name {
            "JWT_PRIVATE_KEY_FILE" if !variables.contains_key("JWT_PRIVATE_KEY") => {
                Some(KEY_FILE.to_owned())
            }
            _ => variables.get(name).cloned(),
        };
        Config::from_lookup(with_key_file)
    }

    fn parse_exactly(variables: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let variables: HashMap<String, String> = variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        Config::from_lookup(|name| variables.get(name).cloned())
    }

    #[test]
    fn refresh_cookies_are_secure_unless_turned_off() {
        let default = parse(&[("DATABASE_URL", URL)]).expect("valid");
        assert!(default.auth.secure_cookies);
        let plain =
            parse(&[("DATABASE_URL", URL), ("REFRESH_COOKIE_SECURE", "false")]).expect("valid");
        assert!(!plain.auth.secure_cookies);
        assert!(matches!(
            parse(&[("DATABASE_URL", URL), ("REFRESH_COOKIE_SECURE", "no")]),
            Err(ConfigError::InvalidFlag {
                name: "REFRESH_COOKIE_SECURE",
                ..
            })
        ));
    }

    #[test]
    fn uses_defaults_for_optional_variables() {
        let config = parse(&[("DATABASE_URL", URL)]).expect("valid config");
        assert_eq!(config.database_url.expose(), URL);
        assert_eq!(config.port, Port::DEFAULT);
        assert_eq!(config.log_filter.as_str(), "info");
        assert_eq!(config.signing_key, SigningKeySource::File(KEY_FILE.into()));
    }

    #[test]
    fn requires_one_signing_key_source() {
        assert_eq!(
            parse_exactly(&[("DATABASE_URL", URL)]),
            Err(ConfigError::MissingSigningKey)
        );
        assert_eq!(
            parse_exactly(&[
                ("DATABASE_URL", URL),
                ("JWT_PRIVATE_KEY_FILE", KEY_FILE),
                ("JWT_PRIVATE_KEY", "pem"),
            ]),
            Err(ConfigError::AmbiguousSigningKey)
        );
        let config = parse_exactly(&[("DATABASE_URL", URL), ("JWT_PRIVATE_KEY", "pem")])
            .expect("valid config");
        assert_eq!(config.signing_key, SigningKeySource::Inline("pem".into()));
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
