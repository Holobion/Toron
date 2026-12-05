/// A UTC instant, in milliseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Timestamp(u64);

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
}

/// Converts a count of days since 1970-01-01 into a (year, month, day) civil date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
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
    fn formats_a_leap_day() {
        assert_eq!(
            Timestamp::from_millis(1_709_164_800_000).format_utc(),
            "29/02/2024 00:00"
        );
    }
}
