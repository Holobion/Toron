use std::{fmt, str::FromStr};

use thiserror::Error;

use super::{LocalDate, LocalDateTime};

const WHENEVER: &str = "whenever";

/// When a task is to be done, in the local time of its user.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TaskSchedule {
    /// To be finished by the end of that day.
    Deadline(LocalDate),
    /// To be done at that moment.
    At(LocalDateTime),
    /// Takes place during that time slot, such as an event.
    Window(TimeWindow),
    /// No date: to be planned.
    #[default]
    Whenever,
}

/// A time slot that ends after it starts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeWindow {
    start: LocalDateTime,
    end: LocalDateTime,
}

/// Reason a raw value is not a valid [`TaskSchedule`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum TaskScheduleError {
    #[error(
        "must be whenever, deadline:YYYY-MM-DD, at:YYYY-MM-DDTHH:MM or window:YYYY-MM-DDTHH:MM/YYYY-MM-DDTHH:MM, with existing dates from 1970 on"
    )]
    Malformed,
    #[error("the window must end after it starts")]
    EndsBeforeStart,
}

impl TimeWindow {
    /// Builds the window from `start` to `end`.
    ///
    /// Returns [`TaskScheduleError::EndsBeforeStart`] unless `end` is later than `start`.
    pub fn new(start: LocalDateTime, end: LocalDateTime) -> Result<Self, TaskScheduleError> {
        if end <= start {
            return Err(TaskScheduleError::EndsBeforeStart);
        }
        Ok(Self { start, end })
    }
}

impl FromStr for TaskSchedule {
    type Err = TaskScheduleError;

    /// Parses the canonical text of a schedule, as written by its `Display`.
    ///
    /// Returns a [`TaskScheduleError`] when the text has another form or the window does not end
    /// after it starts.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if raw == WHENEVER {
            return Ok(Self::Whenever);
        }
        let moment = |raw| LocalDateTime::parse(raw).map_err(|_| TaskScheduleError::Malformed);
        match raw.split_once(':') {
            Some(("deadline", date)) => LocalDate::parse(date)
                .map(Self::Deadline)
                .map_err(|_| TaskScheduleError::Malformed),
            Some(("at", at)) => moment(at).map(Self::At),
            Some(("window", window)) => {
                let (start, end) = window.split_once('/').ok_or(TaskScheduleError::Malformed)?;
                TimeWindow::new(moment(start)?, moment(end)?).map(Self::Window)
            }
            _ => Err(TaskScheduleError::Malformed),
        }
    }
}

impl fmt::Display for TaskSchedule {
    /// Writes the canonical text used in the API and the database.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Deadline(date) => write!(formatter, "deadline:{date}"),
            Self::At(moment) => write!(formatter, "at:{moment}"),
            Self::Window(window) => write!(formatter, "window:{}/{}", window.start, window.end),
            Self::Whenever => formatter.write_str(WHENEVER),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_kind() {
        for raw in [
            "whenever",
            "deadline:2027-01-02",
            "at:2027-01-02T14:00",
            "window:2027-01-02T14:00/2027-01-03T09:30",
        ] {
            let schedule: TaskSchedule = raw.parse().expect(raw);
            assert_eq!(schedule.to_string(), raw);
        }
        assert_eq!(TaskSchedule::default(), TaskSchedule::Whenever);
    }

    #[test]
    fn rejects_a_window_that_does_not_end_after_it_starts() {
        for raw in [
            "window:2027-01-02T14:00/2027-01-02T13:59",
            "window:2027-01-02T14:00/2027-01-02T14:00",
        ] {
            assert_eq!(
                raw.parse::<TaskSchedule>(),
                Err(TaskScheduleError::EndsBeforeStart),
                "{raw}"
            );
        }
    }

    #[test]
    fn rejects_unknown_or_incomplete_texts() {
        for raw in [
            "",
            "Whenever",
            "whenever:2027-01-02",
            "deadline",
            "deadline:2027-02-30",
            "deadline:2027-01-02T14:00",
            "at:2027-01-02",
            "at:2027-01-02T14:00Z",
            "window:2027-01-02T14:00",
            "window:/",
            "someday:2027-01-02",
        ] {
            assert_eq!(
                raw.parse::<TaskSchedule>(),
                Err(TaskScheduleError::Malformed),
                "{raw}"
            );
        }
    }
}
