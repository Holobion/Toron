use std::fmt;

use super::ConfigError;

/// TCP port the HTTP server listens on, never zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Port(u16);

impl Port {
    /// Port used when `PORT` is not set.
    pub const DEFAULT: Self = Self(3000);

    /// Builds a [`Port`] from `raw`.
    ///
    /// Returns [`ConfigError::InvalidPort`] when `raw` is not a number between 1 and 65535.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        match raw.trim().parse::<u16>() {
            Ok(0) | Err(_) => Err(ConfigError::InvalidPort {
                value: raw.to_owned(),
            }),
            Ok(port) => Ok(Self(port)),
        }
    }

    /// Returns the port number.
    pub fn get(self) -> u16 {
        self.0
    }
}

impl fmt::Display for Port {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_port() {
        assert_eq!(Port::parse(" 8080 ").expect("valid").get(), 8080);
    }

    #[test]
    fn rejects_zero_out_of_range_and_text() {
        for raw in ["0", "65536", "-1", "http", ""] {
            assert_eq!(
                Port::parse(raw),
                Err(ConfigError::InvalidPort {
                    value: raw.to_owned()
                })
            );
        }
    }
}
