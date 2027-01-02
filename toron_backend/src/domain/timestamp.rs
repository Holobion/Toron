use std::{fmt, time::Duration};

use chrono::{DateTime, SecondsFormat, SubsecRound, Utc};
use thiserror::Error;

/// Reason a raw value is not a valid [`Timestamp`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must be an RFC 3339 date and time, such as 2026-01-31T09:30:00Z")]
pub struct TimestampError;

/// A UTC instant with microsecond precision, the precision PostgreSQL `timestamptz` keeps.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    /// Builds a [`Timestamp`] from `instant`, dropping anything finer than a microsecond.
    pub fn from_datetime(instant: DateTime<Utc>) -> Self {
        Self(instant.trunc_subsecs(6))
    }

    /// Parses an RFC 3339 date and time with any offset, converted to UTC.
    ///
    /// Returns [`TimestampError`] when `raw` is not RFC 3339.
    pub fn parse(raw: &str) -> Result<Self, TimestampError> {
        DateTime::parse_from_rfc3339(raw.trim())
            .map(|instant| Self::from_datetime(instant.with_timezone(&Utc)))
            .map_err(|_| TimestampError)
    }

    /// Returns the instant `duration` earlier.
    pub fn minus(self, duration: Duration) -> Self {
        Self(self.0 - duration)
    }

    /// Returns the instant as a UTC date and time.
    pub fn as_datetime(self) -> DateTime<Utc> {
        self.0
    }
}

impl fmt::Display for Timestamp {
    /// Formats the instant as RFC 3339 in UTC with microseconds, such as `2026-01-31T09:30:00.000000Z`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.to_rfc3339_opts(SecondsFormat::Micros, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc3339_and_converts_to_utc() {
        let parsed = Timestamp::parse("2026-01-31T10:30:00+01:00").expect("valid");
        assert_eq!(parsed.to_string(), "2026-01-31T09:30:00.000000Z");
    }

    #[test]
    fn keeps_microseconds_only() {
        let parsed = Timestamp::parse("2026-01-31T09:30:00.123456789Z").expect("valid");
        assert_eq!(parsed.to_string(), "2026-01-31T09:30:00.123456Z");
    }

    #[test]
    fn goes_back_in_time() {
        let noon = Timestamp::parse("2026-01-31T12:00:00Z").expect("valid");
        assert_eq!(
            noon.minus(Duration::from_secs(3_600)),
            Timestamp::parse("2026-01-31T11:00:00Z").expect("valid")
        );
    }

    #[test]
    fn rejects_other_formats() {
        for raw in ["31/01/2026 09:30", "2026-01-31", "1769851800000", ""] {
            assert_eq!(Timestamp::parse(raw), Err(TimestampError), "{raw}");
        }
    }
}
