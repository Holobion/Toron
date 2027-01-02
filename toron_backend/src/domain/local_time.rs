use std::fmt;

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use thiserror::Error;

const DATE_FORMAT: &str = "%Y-%m-%d";
const DATE_TIME_FORMAT: &str = "%Y-%m-%dT%H:%M";
const FIRST_YEAR: i32 = 1970;
const LAST_YEAR: i32 = 9999;

/// Reason a raw value is not a valid [`LocalDate`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must be an existing date from 1970 on, such as 2026-01-31")]
pub struct LocalDateError;

/// Reason a raw value is not a valid [`LocalDateTime`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must be an existing local date and time from 1970 on, such as 2026-01-31T09:30")]
pub struct LocalDateTimeError;

/// A calendar day as its user reads it, without a time zone.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocalDate(NaiveDate);

/// A wall-clock date and time to the minute, without a time zone.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocalDateTime(NaiveDateTime);

fn is_supported(date: NaiveDate) -> bool {
    (FIRST_YEAR..=LAST_YEAR).contains(&date.year())
}

impl LocalDate {
    /// Parses a date written exactly as `YYYY-MM-DD`.
    ///
    /// Returns [`LocalDateError`] for another format, a day that does not exist or a year before 1970.
    pub fn parse(raw: &str) -> Result<Self, LocalDateError> {
        NaiveDate::parse_from_str(raw, DATE_FORMAT)
            .ok()
            .filter(|date| is_supported(*date))
            .map(Self)
            .filter(|date| date.to_string() == raw)
            .ok_or(LocalDateError)
    }

    /// Builds the day from a stored date.
    ///
    /// Returns [`LocalDateError`] for a year before 1970 or after 9999.
    pub fn from_date(date: NaiveDate) -> Result<Self, LocalDateError> {
        if is_supported(date) {
            Ok(Self(date))
        } else {
            Err(LocalDateError)
        }
    }

    /// Returns the day as a calendar date.
    pub fn as_date(self) -> NaiveDate {
        self.0
    }
}

impl fmt::Display for LocalDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0.format(DATE_FORMAT))
    }
}

impl LocalDateTime {
    /// Parses a date and time written exactly as `YYYY-MM-DDTHH:MM`.
    ///
    /// Returns [`LocalDateTimeError`] for another format (a time zone included), a moment that
    /// does not exist or a year before 1970.
    pub fn parse(raw: &str) -> Result<Self, LocalDateTimeError> {
        NaiveDateTime::parse_from_str(raw, DATE_TIME_FORMAT)
            .ok()
            .filter(|moment| is_supported(moment.date()))
            .map(Self)
            .filter(|moment| moment.to_string() == raw)
            .ok_or(LocalDateTimeError)
    }
}

impl fmt::Display for LocalDateTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0.format(DATE_TIME_FORMAT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_dates_and_times() {
        for raw in ["1970-01-01", "2028-02-29", "9999-12-31"] {
            assert_eq!(LocalDate::parse(raw).expect(raw).to_string(), raw);
        }
        for raw in ["2027-01-02T00:00", "2027-01-02T23:59"] {
            assert_eq!(LocalDateTime::parse(raw).expect(raw).to_string(), raw);
        }
    }

    #[test]
    fn rejects_dates_that_do_not_exist_or_are_written_otherwise() {
        for raw in [
            "",
            "2027-02-29",
            "2027-13-01",
            "2027-1-2",
            "02/01/2027",
            " 2027-01-02",
            "1969-12-31",
            "+12027-01-02",
            "2027-01-02T10:00",
        ] {
            assert_eq!(LocalDate::parse(raw), Err(LocalDateError), "{raw}");
        }
    }

    #[test]
    fn rejects_times_with_a_zone_seconds_or_out_of_range() {
        for raw in [
            "2027-01-02",
            "2027-01-02T24:00",
            "2027-01-02T10:60",
            "2027-01-02T9:30",
            "2027-01-02T10:00Z",
            "2027-01-02T10:00:00",
            "2027-01-02 10:00",
        ] {
            assert_eq!(LocalDateTime::parse(raw), Err(LocalDateTimeError), "{raw}");
        }
    }
}
