use super::civil::{civil_from_days, days_from_civil, days_in_month};
use std::fmt;

/// A UTC instant, in milliseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Timestamp(u64);

/// Reason a text is not a valid RFC 3339 instant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimestampError;

impl fmt::Display for TimestampError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not an RFC 3339 date and time, such as 2026-01-31T09:30:00Z")
    }
}

impl Timestamp {
    /// Builds a [`Timestamp`] from milliseconds since the Unix epoch.
    pub fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// Formats the instant in UTC as `DD/MM/YYYY HH:MM`.
    pub fn format_utc(self) -> String {
        let seconds = self.0 / 1000;
        let days = (seconds / 86_400) as i64;
        let seconds_of_day = seconds % 86_400;
        let (year, month, day) = civil_from_days(days);
        format!(
            "{day:02}/{month:02}/{year:04} {:02}:{:02}",
            seconds_of_day / 3600,
            seconds_of_day % 3600 / 60
        )
    }

    #[allow(dead_code, reason = "used by browser storage")]
    /// Returns the milliseconds since the Unix epoch.
    pub fn as_millis(self) -> u64 {
        self.0
    }

    /// Returns how long after `earlier` this instant is, or zero when it is not after it.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(dead_code, reason = "only the browser build shows reminders")
    )]
    pub fn duration_since(self, earlier: Self) -> std::time::Duration {
        std::time::Duration::from_millis(self.0.saturating_sub(earlier.0))
    }

    /// Formats the instant as RFC 3339 in UTC with milliseconds, such as `2026-01-31T09:30:00.000Z`,
    /// the text exchanged with the local database and the backend.
    pub fn to_rfc3339(self) -> String {
        let seconds = self.0 / 1000;
        let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
        let seconds_of_day = seconds % 86_400;
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
            seconds_of_day / 3600,
            seconds_of_day % 3600 / 60,
            seconds_of_day % 60,
            self.0 % 1000
        )
    }

    /// Parses an RFC 3339 instant from or after 1970: a date, `T` or a space, a time with optional
    /// fractional seconds (kept to the millisecond), then `Z`, an offset such as `+02:00`, or
    /// nothing (UTC).
    ///
    /// Returns [`TimestampError`] when `raw` is not such an instant.
    pub fn parse_rfc3339(raw: &str) -> Result<Self, TimestampError> {
        let raw = raw.trim();
        let bytes = raw.as_bytes();
        if bytes.len() < 19 || !matches!(bytes[10], b'T' | b't' | b' ') {
            return Err(TimestampError);
        }
        let year = digits(raw, 0..4)?;
        let month = digits(raw, 5..7)?;
        let day = digits(raw, 8..10)?;
        let (hour, minute, second) = (
            digits(raw, 11..13)?,
            digits(raw, 14..16)?,
            digits(raw, 17..19)?,
        );
        if [bytes[4], bytes[7], bytes[13], bytes[16]] != *b"--::"
            || !(1..=12).contains(&month)
            || day < 1
            || day > days_in_month(year, month)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(TimestampError);
        }
        let (millis, rest) = fraction_millis(&raw[19..])?;
        let offset_seconds = offset_seconds(rest)?;
        let days = days_from_civil(year as i64, month, day);
        let total = days * 86_400 + (hour * 3600 + minute * 60 + second) as i64 - offset_seconds;
        let total_millis = total
            .checked_mul(1000)
            .and_then(|value| value.checked_add(millis as i64))
            .ok_or(TimestampError)?;
        u64::try_from(total_millis)
            .map(Self)
            .map_err(|_| TimestampError)
    }
}

fn digits(raw: &str, range: std::ops::Range<usize>) -> Result<u32, TimestampError> {
    let part = raw.get(range).ok_or(TimestampError)?;
    if part.bytes().all(|byte| byte.is_ascii_digit()) {
        part.parse().map_err(|_| TimestampError)
    } else {
        Err(TimestampError)
    }
}

/// Splits optional fractional seconds (`.123456`) off `rest`, returning them in milliseconds.
fn fraction_millis(rest: &str) -> Result<(u32, &str), TimestampError> {
    let Some(fraction) = rest.strip_prefix('.') else {
        return Ok((0, rest));
    };
    let length = fraction.bytes().take_while(u8::is_ascii_digit).count();
    if length == 0 {
        return Err(TimestampError);
    }
    let millis = fraction[..length.min(3)]
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(3)
        .fold(0, |value, digit| value * 10 + u32::from(digit - b'0'));
    Ok((millis, &fraction[length..]))
}

/// Reads a UTC offset (`Z`, `+HH:MM`, `-HH:MM`, `+HH`, or nothing) in seconds east of UTC.
fn offset_seconds(rest: &str) -> Result<i64, TimestampError> {
    let sign = match rest.as_bytes().first() {
        None => return Ok(0),
        Some(b'Z' | b'z') if rest.len() == 1 => return Ok(0),
        Some(b'+') => 1,
        Some(b'-') => -1,
        Some(_) => return Err(TimestampError),
    };
    let hours = digits(rest, 1..3)?;
    let minutes = match rest.len() {
        3 => 0,
        6 if rest.as_bytes()[3] == b':' => digits(rest, 4..6)?,
        5 => digits(rest, 3..5)?,
        _ => return Err(TimestampError),
    };
    if hours > 23 || minutes > 59 {
        return Err(TimestampError);
    }
    Ok(sign * i64::from(hours * 3600 + minutes * 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_the_epoch() {
        assert_eq!(Timestamp::from_millis(0).format_utc(), "01/01/1970 00:00");
    }

    #[test]
    fn formats_a_known_instant() {
        assert_eq!(
            Timestamp::from_millis(1_700_000_000_000).format_utc(),
            "14/11/2023 22:13"
        );
    }

    #[test]
    fn round_trips_through_rfc3339() {
        for millis in [0, 1_700_000_000_123, 1_709_164_800_000, 4_102_444_799_999] {
            let instant = Timestamp::from_millis(millis);
            assert_eq!(Timestamp::parse_rfc3339(&instant.to_rfc3339()), Ok(instant));
        }
        assert_eq!(
            Timestamp::from_millis(1_700_000_000_123).to_rfc3339(),
            "2023-11-14T22:13:20.123Z"
        );
    }

    #[test]
    fn parses_the_formats_of_the_database_and_the_sync_service() {
        let expected = Ok(Timestamp::from_millis(1_769_851_800_123));
        for raw in [
            "2026-01-31T09:30:00.123Z",
            "2026-01-31T09:30:00.123456Z",
            "2026-01-31 09:30:00.123456Z",
            "2026-01-31 09:30:00.1239",
            "2026-01-31T10:30:00.123+01:00",
            "2026-01-31T08:30:00.123-0100",
        ] {
            assert_eq!(Timestamp::parse_rfc3339(raw), expected, "{raw}");
        }
        assert_eq!(
            Timestamp::parse_rfc3339("2026-01-31T09:30:00Z"),
            Ok(Timestamp::from_millis(1_769_851_800_000))
        );
    }

    #[test]
    fn rejects_invalid_instants() {
        for raw in [
            "",
            "2026-01-31",
            "2026-13-01T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "2026-01-31T24:00:00Z",
            "2026-01-31T09:30:00.Z",
            "2026-01-31T09:30:00+25:00",
            "2026-01-31X09:30:00Z",
            "1969-12-31T23:59:59Z",
            "two thousand",
        ] {
            assert_eq!(Timestamp::parse_rfc3339(raw), Err(TimestampError), "{raw}");
        }
    }

    #[test]
    fn formats_a_leap_day() {
        assert_eq!(
            Timestamp::from_millis(1_709_164_800_000).format_utc(),
            "29/02/2024 00:00"
        );
    }
}
