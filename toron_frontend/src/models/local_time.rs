use super::civil::{civil_from_days, days_from_civil, days_in_month};
use std::fmt;

const FIRST_YEAR: u32 = 1970;
const LAST_YEAR: u32 = 9999;

/// Reason a text is not a valid [`LocalDate`], [`TimeOfDay`] or [`LocalDateTime`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalTimeError;

/// A calendar day as the user reads it, without a time zone.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocalDate {
    year: u32,
    month: u32,
    day: u32,
}

/// A wall-clock time to the minute.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TimeOfDay {
    hour: u32,
    minute: u32,
}

/// A wall-clock date and time to the minute, without a time zone.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocalDateTime {
    pub date: LocalDate,
    pub time: TimeOfDay,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// Reads a number written with exactly `length` digits.
fn digits(raw: &str, length: usize) -> Result<u32, LocalTimeError> {
    if raw.len() == length && raw.bytes().all(|byte| byte.is_ascii_digit()) {
        raw.parse().map_err(|_| LocalTimeError)
    } else {
        Err(LocalTimeError)
    }
}

impl LocalDate {
    /// 1970-01-01, the first supported day.
    pub const EPOCH: Self = Self {
        year: FIRST_YEAR,
        month: 1,
        day: 1,
    };

    /// Builds the date `day`/`month`/`year`.
    ///
    /// Returns [`LocalTimeError`] when that day does not exist or its year is not between 1970 and 9999.
    pub fn new(year: u32, month: u32, day: u32) -> Result<Self, LocalTimeError> {
        let exists = (FIRST_YEAR..=LAST_YEAR).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day);
        if exists {
            Ok(Self { year, month, day })
        } else {
            Err(LocalTimeError)
        }
    }

    /// Parses a date written exactly as `YYYY-MM-DD`, the value of a date input.
    ///
    /// Returns [`LocalTimeError`] for another format or a day that does not exist.
    pub fn parse(raw: &str) -> Result<Self, LocalTimeError> {
        let mut parts = raw.split('-');
        let mut next = |length| digits(parts.next().ok_or(LocalTimeError)?, length);
        let (year, month, day) = (next(4)?, next(2)?, next(2)?);
        if parts.next().is_some() {
            return Err(LocalTimeError);
        }
        Self::new(year, month, day)
    }

    pub fn year(self) -> u32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    fn day_number(self) -> i64 {
        days_from_civil(i64::from(self.year), self.month, self.day)
    }

    /// Returns how many days after `self` the date `other` is (negative when it is before).
    pub fn days_until(self, other: Self) -> i64 {
        other.day_number() - self.day_number()
    }

    /// Returns the day `days` days later (earlier when negative), or `None` when it is not
    /// between 1970 and 9999.
    pub fn plus_days(self, days: i64) -> Option<Self> {
        let (year, month, day) = civil_from_days(self.day_number().checked_add(days)?);
        Self::new(u32::try_from(year).ok()?, month, day).ok()
    }

    /// Returns the day of the week.
    pub fn weekday(self) -> Weekday {
        match (self.day_number() + 3).rem_euclid(7) {
            0 => Weekday::Monday,
            1 => Weekday::Tuesday,
            2 => Weekday::Wednesday,
            3 => Weekday::Thursday,
            4 => Weekday::Friday,
            5 => Weekday::Saturday,
            _ => Weekday::Sunday,
        }
    }

    /// Returns this day at `time`.
    pub fn at(self, time: TimeOfDay) -> LocalDateTime {
        LocalDateTime { date: self, time }
    }
}

impl fmt::Display for LocalDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        )
    }
}

impl TimeOfDay {
    /// 00:00, the first minute of a day.
    pub const MIDNIGHT: Self = Self { hour: 0, minute: 0 };

    /// Parses a time written exactly as `HH:MM`, the value of a time input.
    ///
    /// Returns [`LocalTimeError`] for another format or a time out of range.
    pub fn parse(raw: &str) -> Result<Self, LocalTimeError> {
        let (hour, minute) = raw.split_once(':').ok_or(LocalTimeError)?;
        let (hour, minute) = (digits(hour, 2)?, digits(minute, 2)?);
        if hour > 23 || minute > 59 {
            return Err(LocalTimeError);
        }
        Ok(Self { hour, minute })
    }

    /// Returns `hour` o'clock; panics unless it is between 0 and 23, at compile time in a constant.
    pub const fn from_hour(hour: u32) -> Self {
        assert!(hour < 24, "a day has 24 hours");
        Self { hour, minute: 0 }
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:02}:{:02}", self.hour, self.minute)
    }
}

impl LocalDateTime {
    /// Parses a date and time written exactly as `YYYY-MM-DDTHH:MM`, the value of a
    /// `datetime-local` input.
    ///
    /// Returns [`LocalTimeError`] for another format or a moment that does not exist.
    pub fn parse(raw: &str) -> Result<Self, LocalTimeError> {
        let (date, time) = raw.split_once('T').ok_or(LocalTimeError)?;
        Ok(LocalDate::parse(date)?.at(TimeOfDay::parse(time)?))
    }

    /// Returns how many minutes after `self` the moment `other` is (negative when it is before).
    pub fn minutes_until(self, other: Self) -> i64 {
        let minute_of_day = |time: TimeOfDay| i64::from(time.hour * 60 + time.minute);
        self.date.days_until(other.date) * 24 * 60 + minute_of_day(other.time)
            - minute_of_day(self.time)
    }
}

impl fmt::Display for LocalDateTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}T{}", self.date, self.time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(raw: &str) -> LocalDate {
        LocalDate::parse(raw).expect(raw)
    }

    #[test]
    fn round_trips_dates_and_times() {
        for raw in ["1970-01-01", "2028-02-29", "9999-12-31"] {
            assert_eq!(date(raw).to_string(), raw);
        }
        for raw in ["2027-01-02T00:00", "2027-01-02T23:59"] {
            assert_eq!(LocalDateTime::parse(raw).expect(raw).to_string(), raw);
        }
    }

    #[test]
    fn counts_the_minutes_between_two_moments() {
        let moment = |raw| LocalDateTime::parse(raw).expect(raw);
        let evening = moment("2027-01-02T23:50");
        assert_eq!(evening.minutes_until(moment("2027-01-03T00:20")), 30);
        assert_eq!(evening.minutes_until(moment("2027-01-02T22:50")), -60);
    }

    #[test]
    fn rejects_dates_that_do_not_exist_or_are_written_otherwise() {
        for raw in [
            "",
            "2027-02-29",
            "2027-13-01",
            "2027-00-10",
            "2027-1-2",
            "2027-01-02-03",
            "02/01/2027",
            "1969-12-31",
            "+027-01-02",
        ] {
            assert_eq!(LocalDate::parse(raw), Err(LocalTimeError), "{raw}");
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
            assert_eq!(LocalDateTime::parse(raw), Err(LocalTimeError), "{raw}");
        }
    }

    #[test]
    fn counts_days_across_months_and_years() {
        assert_eq!(date("2026-12-31").days_until(date("2027-01-02")), 2);
        assert_eq!(date("2027-01-02").days_until(date("2026-12-31")), -2);
    }

    #[test]
    fn adds_days_within_the_supported_years() {
        for (from, days, expected) in [
            ("2026-12-31", 2, Some("2027-01-02")),
            ("2028-03-01", -1, Some("2028-02-29")),
            ("1970-01-01", -1, None),
            ("9999-12-31", 1, None),
        ] {
            assert_eq!(date(from).plus_days(days), expected.map(date), "{from}");
        }
    }

    #[test]
    fn knows_the_day_of_the_week() {
        assert_eq!(date("1970-01-01").weekday(), Weekday::Thursday);
        assert_eq!(date("2027-01-02").weekday(), Weekday::Saturday);
        assert_eq!(date("2027-01-04").weekday(), Weekday::Monday);
    }

    #[test]
    fn orders_moments_in_time() {
        let moment = |raw| LocalDateTime::parse(raw).expect(raw);
        assert!(moment("2026-12-31T23:59") < moment("2027-01-01T00:00"));
        assert!(moment("2027-01-01T09:59") < moment("2027-01-01T10:00"));
    }
}
