use std::time::Duration;

use super::ConfigError;

/// `aud` claim of access tokens; PowerSync accepts only tokens for its configured audience.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenAudience(String);

impl TokenAudience {
    /// Audience used when `JWT_AUDIENCE` is not set.
    pub const DEFAULT: &'static str = "toron";

    /// Builds a [`TokenAudience`] from `raw`: 1 to 200 characters without spaces.
    ///
    /// Returns [`ConfigError::InvalidAudience`] otherwise.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        let trimmed = raw.trim();
        let valid = !trimmed.is_empty()
            && trimmed.chars().count() <= 200
            && !trimmed.chars().any(char::is_whitespace);
        if valid {
            Ok(Self(trimmed.to_owned()))
        } else {
            Err(ConfigError::InvalidAudience {
                value: raw.to_owned(),
            })
        }
    }

    /// Returns the audience as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for TokenAudience {
    fn default() -> Self {
        Self(Self::DEFAULT.to_owned())
    }
}

/// Lifetime of an access token: 1 minute to 24 hours (the longest PowerSync accepts).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AccessTokenTtl(Duration);

impl AccessTokenTtl {
    /// Lifetime used when `ACCESS_TOKEN_TTL_SECONDS` is not set: 15 minutes.
    pub const DEFAULT: Self = Self(Duration::from_secs(15 * 60));
    const MIN_SECONDS: u64 = 60;
    const MAX_SECONDS: u64 = 24 * 60 * 60;

    /// Builds an [`AccessTokenTtl`] from a number of seconds given as text.
    ///
    /// Returns [`ConfigError::InvalidAccessTokenTtl`] when it is not a number from 60 to 86400.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        match raw.trim().parse::<u64>() {
            Ok(seconds) if (Self::MIN_SECONDS..=Self::MAX_SECONDS).contains(&seconds) => {
                Ok(Self(Duration::from_secs(seconds)))
            }
            _ => Err(ConfigError::InvalidAccessTokenTtl {
                value: raw.to_owned(),
            }),
        }
    }

    /// Returns the lifetime.
    pub fn get(self) -> Duration {
        self.0
    }
}

/// Requests one client address may send to the authentication endpoints per minute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuthRateLimit(u32);

impl AuthRateLimit {
    /// Limit used when `AUTH_RATE_LIMIT_PER_MINUTE` is not set.
    pub const DEFAULT: Self = Self(30);

    /// Builds an [`AuthRateLimit`] from text.
    ///
    /// Returns [`ConfigError::InvalidRateLimit`] when it is not a number from 1 to 100000.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        match raw.trim().parse::<u32>() {
            Ok(limit) if (1..=100_000).contains(&limit) => Ok(Self(limit)),
            _ => Err(ConfigError::InvalidRateLimit {
                value: raw.to_owned(),
            }),
        }
    }

    /// Returns the number of requests allowed per minute.
    pub fn per_minute(self) -> u32 {
        self.0
    }
}

/// Settings of accounts and tokens.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthSettings {
    pub audience: TokenAudience,
    pub access_token_ttl: AccessTokenTtl,
    pub rate_limit: AuthRateLimit,
    /// Whether the client address is read from `X-Real-IP`, set by the reverse proxy.
    pub trust_proxy_headers: bool,
    /// Whether the refresh token cookie is marked `Secure` (HTTPS only, plus `localhost`).
    pub secure_cookies: bool,
}

impl Default for AuthSettings {
    fn default() -> Self {
        Self {
            audience: TokenAudience::default(),
            access_token_ttl: AccessTokenTtl::DEFAULT,
            rate_limit: AuthRateLimit::DEFAULT,
            trust_proxy_headers: false,
            secure_cookies: true,
        }
    }
}

/// Parses a `true` or `false` flag (case insensitive).
///
/// Returns [`ConfigError::InvalidFlag`] for any other value.
pub fn parse_flag(name: &'static str, raw: &str) -> Result<bool, ConfigError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ConfigError::InvalidFlag {
            name,
            value: raw.to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audience_is_a_word_without_spaces() {
        assert_eq!(
            TokenAudience::parse(" toron-powersync ")
                .expect("valid")
                .as_str(),
            "toron-powersync"
        );
        for raw in ["", "two words"] {
            assert!(TokenAudience::parse(raw).is_err(), "{raw:?}");
        }
    }

    #[test]
    fn ttl_is_between_a_minute_and_a_day() {
        assert_eq!(
            AccessTokenTtl::parse("60").expect("valid").get(),
            Duration::from_secs(60)
        );
        assert!(AccessTokenTtl::parse("86400").is_ok());
        for raw in ["59", "86401", "15m", "-1"] {
            assert!(AccessTokenTtl::parse(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn rate_limit_is_positive_and_bounded() {
        assert_eq!(AuthRateLimit::parse("5").expect("valid").per_minute(), 5);
        for raw in ["0", "100001", "many"] {
            assert!(AuthRateLimit::parse(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn flags_are_true_or_false() {
        assert_eq!(parse_flag("X", "TRUE"), Ok(true));
        assert_eq!(parse_flag("X", " false "), Ok(false));
        assert!(parse_flag("X", "yes").is_err());
    }
}
