use tracing_subscriber::EnvFilter;

use super::ConfigError;

/// Validated `tracing` filter directives, such as `info` or `toron_backend=debug,tower_http=info`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogFilter(String);

impl LogFilter {
    /// Filter used when `RUST_LOG` is not set.
    pub const DEFAULT: &'static str = "info";

    /// Builds a [`LogFilter`] from `raw`.
    ///
    /// Returns [`ConfigError::InvalidLogFilter`] when `raw` is not a valid filter.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        let trimmed = raw.trim();
        EnvFilter::try_new(trimmed).map_err(|error| ConfigError::InvalidLogFilter {
            value: raw.to_owned(),
            reason: error.to_string(),
        })?;
        Ok(Self(trimmed.to_owned()))
    }

    /// Builds the `tracing` filter these directives describe.
    pub fn to_env_filter(&self) -> EnvFilter {
        EnvFilter::new(&self.0)
    }

    /// Returns the directives as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_levels_and_targets() {
        for raw in ["info", "debug", "toron_backend=debug,tower_http=info"] {
            assert_eq!(LogFilter::parse(raw).expect("valid").as_str(), raw);
        }
    }

    #[test]
    fn rejects_an_invalid_filter() {
        assert!(matches!(
            LogFilter::parse("toron_backend=loud"),
            Err(ConfigError::InvalidLogFilter { .. })
        ));
    }
}
