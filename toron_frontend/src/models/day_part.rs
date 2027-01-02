use super::{LocalDate, TimeOfDay};

const EVENING_START: TimeOfDay = TimeOfDay::from_hour(18);

/// The part of the day the user is in, as far as planning is concerned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DayPart {
    /// The current day can still be planned.
    Day,
    /// Time to plan the next day.
    Evening,
}

impl DayPart {
    /// Returns the part of the day `time` is in.
    pub fn at(time: TimeOfDay) -> Self {
        if time >= EVENING_START {
            Self::Evening
        } else {
            Self::Day
        }
    }

    /// Returns when the evening starts.
    pub fn evening_start() -> TimeOfDay {
        EVENING_START
    }

    /// Returns the day to plan at this moment of `today`: the next one in the evening.
    pub fn day_to_plan(self, today: LocalDate) -> LocalDate {
        match self {
            Self::Day => today,
            Self::Evening => today.plus_days(1).unwrap_or(today),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_evening_prepares_the_next_day() {
        let today = LocalDate::parse("2027-01-02").expect("date");
        for (time, day) in [
            ("00:00", "2027-01-02"),
            ("17:59", "2027-01-02"),
            ("18:00", "2027-01-03"),
            ("23:59", "2027-01-03"),
        ] {
            let part = DayPart::at(TimeOfDay::parse(time).expect("time"));
            assert_eq!(part.day_to_plan(today).to_string(), day, "{time}");
        }
    }
}
