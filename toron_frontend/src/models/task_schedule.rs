use super::{LocalDate, LocalDateTime, TimeOfDay};
use std::fmt;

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

/// Reason a text or a pair of moments is not a valid [`TaskSchedule`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskScheduleError {
    Malformed,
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

    pub fn start(self) -> LocalDateTime {
        self.start
    }

    pub fn end(self) -> LocalDateTime {
        self.end
    }

    /// Returns the window starting on `day`, with the same times and length, or `None` when it
    /// would end after the last supported day.
    fn moved_to(self, day: LocalDate) -> Option<Self> {
        let length = self.start.date.days_until(self.end.date);
        Some(Self {
            start: day.at(self.start.time),
            end: day.plus_days(length)?.at(self.end.time),
        })
    }
}

impl TaskSchedule {
    /// Parses the canonical text of a schedule, as written by its `Display`.
    ///
    /// Returns a [`TaskScheduleError`] when the text has another form or the window does not end
    /// after it starts.
    pub fn parse(raw: &str) -> Result<Self, TaskScheduleError> {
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

    /// Returns the day the task is for, the first one of a window, or `None` without a date.
    pub fn first_day(self) -> Option<LocalDate> {
        match self {
            Self::Deadline(date) => Some(date),
            Self::At(moment) => Some(moment.date),
            Self::Window(window) => Some(window.start.date),
            Self::Whenever => None,
        }
    }

    /// Returns the last day the task can be done, or `None` without a date.
    pub fn last_day(self) -> Option<LocalDate> {
        match self {
            Self::Window(window) => Some(window.end.date),
            _ => self.first_day(),
        }
    }

    /// Returns the time the task starts at, if it has one.
    pub fn start_time(self) -> Option<TimeOfDay> {
        match self {
            Self::At(moment) => Some(moment.time),
            Self::Window(window) => Some(window.start.time),
            Self::Deadline(_) | Self::Whenever => None,
        }
    }

    /// Returns the moment the schedule is over, or `None` when it has no time.
    pub fn end_time(self) -> Option<LocalDateTime> {
        match self {
            Self::At(moment) => Some(moment),
            Self::Window(window) => Some(window.end),
            Self::Deadline(_) | Self::Whenever => None,
        }
    }

    /// Returns this schedule moved to `day`: a time stays the same, a window keeps its times and
    /// length, and a task without a date gets `day` as its deadline.
    pub fn moved_to(self, day: LocalDate) -> Self {
        match self {
            Self::Deadline(_) | Self::Whenever => Self::Deadline(day),
            Self::At(moment) => Self::At(day.at(moment.time)),
            Self::Window(window) => window.moved_to(day).map_or(self, Self::Window),
        }
    }
}

impl fmt::Display for TaskSchedule {
    /// Writes the canonical text used in the databases and sent to the backend.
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
            assert_eq!(TaskSchedule::parse(raw).expect(raw).to_string(), raw);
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
                TaskSchedule::parse(raw),
                Err(TaskScheduleError::EndsBeforeStart),
                "{raw}"
            );
        }
    }

    #[test]
    fn moving_to_another_day_keeps_the_times_and_the_length() {
        let day = LocalDate::parse("2027-01-31").expect("date");
        for (schedule, expected) in [
            ("whenever", "deadline:2027-01-31"),
            ("deadline:2027-03-01", "deadline:2027-01-31"),
            ("at:2027-03-01T14:00", "at:2027-01-31T14:00"),
            (
                "window:2027-03-01T22:00/2027-03-02T06:00",
                "window:2027-01-31T22:00/2027-02-01T06:00",
            ),
        ] {
            let moved = TaskSchedule::parse(schedule).expect(schedule).moved_to(day);
            assert_eq!(moved.to_string(), expected);
        }
    }

    #[test]
    fn knows_its_days_and_start_time() {
        let parse = |raw| TaskSchedule::parse(raw).expect(raw);
        let window = parse("window:2027-01-02T14:00/2027-01-03T09:30");
        assert_eq!(window.first_day(), LocalDate::parse("2027-01-02").ok());
        assert_eq!(window.last_day(), LocalDate::parse("2027-01-03").ok());
        assert_eq!(window.start_time(), TimeOfDay::parse("14:00").ok());
        let deadline = parse("deadline:2027-01-02");
        assert_eq!(deadline.first_day(), deadline.last_day());
        assert_eq!(deadline.start_time(), None);
        assert_eq!(parse("whenever").first_day(), None);
    }

    #[test]
    fn rejects_unknown_or_incomplete_texts() {
        for raw in [
            "",
            "Whenever",
            "deadline",
            "deadline:2027-02-30",
            "at:2027-01-02",
            "at:2027-01-02T14:00Z",
            "window:2027-01-02T14:00",
            "window:/",
            "someday:2027-01-02",
        ] {
            assert_eq!(
                TaskSchedule::parse(raw),
                Err(TaskScheduleError::Malformed),
                "{raw}"
            );
        }
    }
}
