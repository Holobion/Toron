use crate::error::E2eError;
use std::{env, path::PathBuf, time::Duration};

const DEFAULT_FRONTEND_PORT: u16 = 8090;
const DEFAULT_CHROMEDRIVER_PORT: u16 = 9515;
const DEFAULT_STARTUP_TIMEOUT: Duration = Duration::from_secs(600);

/// Where the frontend under test comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontendSource {
    /// Start `dx serve` from the frontend crate on the given port.
    DevServer { crate_dir: PathBuf, port: u16 },
    /// Use an already running frontend at this base URL.
    External { base_url: String },
}

/// Where the backend the frontend talks to comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendSource {
    /// Start the backend crate with `cargo run`, on the port the dev server proxies `/api` to.
    Start {
        crate_dir: PathBuf,
        database_url: String,
    },
    /// The external frontend already reaches its own backend.
    External,
}

/// Validated settings of an end-to-end run, read from the environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E2eConfig {
    pub frontend: FrontendSource,
    pub backend: BackendSource,
    pub chromedriver_program: String,
    pub chromedriver_port: u16,
    pub headless: bool,
    pub startup_timeout: Duration,
}

impl E2eConfig {
    /// Reads the configuration from `TORON_E2E_*`, `DATABASE_URL` and `CHROMEDRIVER` environment variables.
    ///
    /// Returns an [`E2eError::InvalidEnvironment`] when a variable is set to a value that cannot be parsed.
    pub fn from_env() -> Result<Self, E2eError> {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Builds the configuration from any variable lookup, so parsing can be tested without touching the process environment.
    ///
    /// Returns an [`E2eError::InvalidEnvironment`] when a variable is set to a value that cannot be parsed,
    /// or an [`E2eError::MissingEnvironment`] when the backend must be started and no database URL is given.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, E2eError> {
        let frontend = match lookup("TORON_E2E_FRONTEND_URL") {
            Some(url) => FrontendSource::External {
                base_url: parse_base_url(url)?,
            },
            None => FrontendSource::DevServer {
                crate_dir: default_frontend_crate_dir(),
                port: parse_port(
                    "TORON_E2E_FRONTEND_PORT",
                    lookup("TORON_E2E_FRONTEND_PORT"),
                    DEFAULT_FRONTEND_PORT,
                )?,
            },
        };

        let backend = match &frontend {
            FrontendSource::External { .. } => BackendSource::External,
            FrontendSource::DevServer { .. } => BackendSource::Start {
                crate_dir: default_backend_crate_dir(),
                database_url: lookup("TORON_E2E_DATABASE_URL")
                    .or_else(|| lookup("DATABASE_URL"))
                    .filter(|url| !url.trim().is_empty())
                    .ok_or(E2eError::MissingEnvironment {
                        name: "TORON_E2E_DATABASE_URL",
                        reason: "the backend needs a PostgreSQL database (DATABASE_URL is used too)",
                    })?,
            },
        };

        Ok(Self {
            frontend,
            backend,
            chromedriver_program: lookup("CHROMEDRIVER").unwrap_or_else(|| "chromedriver".into()),
            chromedriver_port: parse_port(
                "TORON_E2E_CHROMEDRIVER_PORT",
                lookup("TORON_E2E_CHROMEDRIVER_PORT"),
                DEFAULT_CHROMEDRIVER_PORT,
            )?,
            headless: parse_bool("TORON_E2E_HEADLESS", lookup("TORON_E2E_HEADLESS"), true)?,
            startup_timeout: parse_seconds(
                "TORON_E2E_STARTUP_TIMEOUT_SECS",
                lookup("TORON_E2E_STARTUP_TIMEOUT_SECS"),
                DEFAULT_STARTUP_TIMEOUT,
            )?,
        })
    }
}

fn default_frontend_crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("toron_frontend")
}

fn default_backend_crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("toron_backend")
}

fn parse_base_url(value: String) -> Result<String, E2eError> {
    if value.starts_with("http://") || value.starts_with("https://") {
        Ok(value.trim_end_matches('/').to_owned())
    } else {
        Err(E2eError::InvalidEnvironment {
            name: "TORON_E2E_FRONTEND_URL",
            value,
            reason: "expected an http:// or https:// URL",
        })
    }
}

fn parse_port(name: &'static str, value: Option<String>, default: u16) -> Result<u16, E2eError> {
    match value {
        None => Ok(default),
        Some(raw) => match raw.parse::<u16>() {
            Ok(port) if port > 0 => Ok(port),
            _ => Err(E2eError::InvalidEnvironment {
                name,
                value: raw,
                reason: "expected a port between 1 and 65535",
            }),
        },
    }
}

fn parse_bool(name: &'static str, value: Option<String>, default: bool) -> Result<bool, E2eError> {
    match value.as_deref() {
        None => Ok(default),
        Some("true" | "1") => Ok(true),
        Some("false" | "0") => Ok(false),
        Some(_) => Err(E2eError::InvalidEnvironment {
            name,
            value: value.unwrap_or_default(),
            reason: "expected true, false, 1 or 0",
        }),
    }
}

fn parse_seconds(
    name: &'static str,
    value: Option<String>,
    default: Duration,
) -> Result<Duration, E2eError> {
    match value {
        None => Ok(default),
        Some(raw) => match raw.parse::<u64>() {
            Ok(seconds) if seconds > 0 => Ok(Duration::from_secs(seconds)),
            _ => Err(E2eError::InvalidEnvironment {
                name,
                value: raw,
                reason: "expected a positive number of seconds",
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn config_from(pairs: &[(&str, &str)]) -> Result<E2eConfig, E2eError> {
        let vars: HashMap<String, String> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        E2eConfig::from_lookup(|name| vars.get(name).cloned())
    }

    const DATABASE: (&str, &str) = (
        "TORON_E2E_DATABASE_URL",
        "postgres://postgres:postgres@localhost:5432/postgres",
    );

    #[test]
    fn uses_defaults_when_nothing_else_is_set() {
        let config = config_from(&[DATABASE]).expect("defaults are valid");
        assert!(matches!(
            config.frontend,
            FrontendSource::DevServer { port: 8090, .. }
        ));
        assert_eq!(config.chromedriver_program, "chromedriver");
        assert_eq!(config.chromedriver_port, 9515);
        assert!(config.headless);
        assert_eq!(config.startup_timeout, Duration::from_secs(600));
        assert!(matches!(
            config.backend,
            BackendSource::Start { database_url, .. } if database_url == DATABASE.1
        ));
    }

    #[test]
    fn needs_a_database_to_start_the_backend() {
        assert!(matches!(
            config_from(&[]),
            Err(E2eError::MissingEnvironment {
                name: "TORON_E2E_DATABASE_URL",
                ..
            })
        ));
        let fallback = config_from(&[("DATABASE_URL", "postgres://db/x")]).expect("fallback");
        assert!(matches!(fallback.backend, BackendSource::Start { .. }));
    }

    #[test]
    fn uses_an_external_frontend_without_trailing_slash() {
        let config = config_from(&[("TORON_E2E_FRONTEND_URL", "http://localhost:8000/")])
            .expect("valid URL");
        assert_eq!(config.backend, BackendSource::External);
        assert_eq!(
            config.frontend,
            FrontendSource::External {
                base_url: "http://localhost:8000".into()
            }
        );
    }

    #[test]
    fn rejects_invalid_values() {
        for (name, value) in [
            ("TORON_E2E_FRONTEND_URL", "localhost:8000"),
            ("TORON_E2E_FRONTEND_PORT", "0"),
            ("TORON_E2E_CHROMEDRIVER_PORT", "70000"),
            ("TORON_E2E_HEADLESS", "yes"),
            ("TORON_E2E_STARTUP_TIMEOUT_SECS", "-1"),
        ] {
            let result = config_from(&[DATABASE, (name, value)]);
            assert!(
                matches!(result, Err(E2eError::InvalidEnvironment { name: n, .. }) if n == name),
                "{name}={value} should be rejected"
            );
        }
    }

    #[test]
    fn parses_headed_mode() {
        let config = config_from(&[DATABASE, ("TORON_E2E_HEADLESS", "false")]).expect("valid flag");
        assert!(!config.headless);
    }
}
