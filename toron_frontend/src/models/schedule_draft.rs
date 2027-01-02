use super::{LocalDate, LocalDateTime, TaskSchedule, TimeOfDay, TimeWindow};

/// The kinds of [`TaskSchedule`] a form offers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ScheduleKind {
    #[default]
    Whenever,
    Deadline,
    At,
    Window,
}

/// Reason the values typed in a form are not a valid [`TaskSchedule`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScheduleDraftError {
    InvalidDate,
    InvalidTime,
    InvalidMoment,
    InvalidWindow,
    EndsBeforeStart,
}

/// The raw values of the schedule form. Each kind keeps its own fields, so switching between
/// kinds loses nothing.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScheduleDraft {
    pub kind: ScheduleKind,
    pub date: String,
    pub moment: String,
    pub start: String,
    pub end: String,
}

impl ScheduleKind {
    /// Every kind, in the order they are offered.
    pub const ALL: [Self; 4] = [Self::Whenever, Self::Deadline, Self::At, Self::Window];

    /// Returns the identifier of the kind in the form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Whenever => "whenever",
            Self::Deadline => "deadline",
            Self::At => "at",
            Self::Window => "window",
        }
    }

    /// Parses an identifier written by [`Self::as_str`], or returns `None`.
    pub fn from_name(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == raw)
    }
}

impl ScheduleDraft {
    /// Validates the fields of the chosen kind.
    ///
    /// Returns a [`ScheduleDraftError`] when one is missing or invalid, or when the window does
    /// not end after it starts.
    pub fn parse(&self) -> Result<TaskSchedule, ScheduleDraftError> {
        match self.kind {
            ScheduleKind::Whenever => Ok(TaskSchedule::Whenever),
            ScheduleKind::Deadline => LocalDate::parse(&self.date)
                .map(TaskSchedule::Deadline)
                .map_err(|_| ScheduleDraftError::InvalidDate),
            ScheduleKind::At => LocalDateTime::parse(&self.moment)
                .map(TaskSchedule::At)
                .map_err(|_| ScheduleDraftError::InvalidMoment),
            ScheduleKind::Window => {
                let moment = |raw: &str| {
                    LocalDateTime::parse(raw).map_err(|_| ScheduleDraftError::InvalidWindow)
                };
                TimeWindow::new(moment(&self.start)?, moment(&self.end)?)
                    .map(TaskSchedule::Window)
                    .map_err(|_| ScheduleDraftError::EndsBeforeStart)
            }
        }
    }
}

impl From<TaskSchedule> for ScheduleDraft {
    /// Fills the form with `schedule`.
    fn from(schedule: TaskSchedule) -> Self {
        match schedule {
            TaskSchedule::Whenever => Self::default(),
            TaskSchedule::Deadline(date) => Self {
                kind: ScheduleKind::Deadline,
                date: date.to_string(),
                ..Self::default()
            },
            TaskSchedule::At(moment) => Self {
                kind: ScheduleKind::At,
                moment: moment.to_string(),
                ..Self::default()
            },
            TaskSchedule::Window(window) => Self {
                kind: ScheduleKind::Window,
                start: window.start().to_string(),
                end: window.end().to_string(),
                ..Self::default()
            },
        }
    }
}

/// Builds the schedule of a captured task from its optional date and time: a date alone is a
/// deadline, a time alone is today (`today`), and neither leaves the task without a date.
///
/// Returns a [`ScheduleDraftError`] when a value that is present is invalid.
pub fn captured_schedule(
    date: &str,
    time: &str,
    today: LocalDate,
) -> Result<TaskSchedule, ScheduleDraftError> {
    let date = (!date.is_empty())
        .then(|| LocalDate::parse(date))
        .transpose()
        .map_err(|_| ScheduleDraftError::InvalidDate)?;
    let time = (!time.is_empty())
        .then(|| TimeOfDay::parse(time))
        .transpose()
        .map_err(|_| ScheduleDraftError::InvalidTime)?;
    Ok(match (date, time) {
        (None, None) => TaskSchedule::Whenever,
        (Some(date), None) => TaskSchedule::Deadline(date),
        (date, Some(time)) => TaskSchedule::At(date.unwrap_or(today).at(time)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule(raw: &str) -> TaskSchedule {
        TaskSchedule::parse(raw).expect(raw)
    }

    #[test]
    fn a_form_filled_from_a_schedule_gives_it_back() {
        for raw in [
            "whenever",
            "deadline:2027-01-02",
            "at:2027-01-02T14:00",
            "window:2027-01-02T14:00/2027-01-02T15:30",
        ] {
            let draft = ScheduleDraft::from(schedule(raw));
            assert_eq!(draft.parse(), Ok(schedule(raw)));
            assert_eq!(
                ScheduleKind::from_name(draft.kind.as_str()),
                Some(draft.kind)
            );
        }
    }

    #[test]
    fn each_kind_needs_its_own_fields() {
        let empty = |kind| ScheduleDraft {
            kind,
            ..ScheduleDraft::default()
        };
        assert_eq!(
            empty(ScheduleKind::Deadline).parse(),
            Err(ScheduleDraftError::InvalidDate)
        );
        assert_eq!(
            empty(ScheduleKind::At).parse(),
            Err(ScheduleDraftError::InvalidMoment)
        );
        assert_eq!(
            empty(ScheduleKind::Window).parse(),
            Err(ScheduleDraftError::InvalidWindow)
        );
    }

    #[test]
    fn a_window_must_end_after_it_starts() {
        let draft = ScheduleDraft {
            kind: ScheduleKind::Window,
            start: "2027-01-02T14:00".to_owned(),
            end: "2027-01-02T13:00".to_owned(),
            ..ScheduleDraft::default()
        };
        assert_eq!(draft.parse(), Err(ScheduleDraftError::EndsBeforeStart));
    }

    #[test]
    fn a_capture_takes_an_optional_date_and_time() {
        let today = LocalDate::parse("2027-01-02").expect("date");
        for (date, time, expected) in [
            ("", "", "whenever"),
            ("2027-01-08", "", "deadline:2027-01-08"),
            ("", "14:00", "at:2027-01-02T14:00"),
            ("2027-01-08", "14:00", "at:2027-01-08T14:00"),
        ] {
            assert_eq!(captured_schedule(date, time, today), Ok(schedule(expected)));
        }
        assert_eq!(
            captured_schedule("2027-02-30", "", today),
            Err(ScheduleDraftError::InvalidDate)
        );
        assert_eq!(
            captured_schedule("", "25:00", today),
            Err(ScheduleDraftError::InvalidTime)
        );
    }
}
