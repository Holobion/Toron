use std::{fmt, str::FromStr};

use thiserror::Error;

/// How important a task is, from `P1` (most) to `P5` (least). `P3`, the middle, is the default.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TaskPriority {
    P1,
    P2,
    #[default]
    P3,
    P4,
    P5,
}

/// Reason a raw value is not a valid [`TaskPriority`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must be one of p1, p2, p3, p4, p5")]
pub struct TaskPriorityError;

impl TaskPriority {
    /// Returns the lowercase name used in the API and the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::P3 => "p3",
            Self::P4 => "p4",
            Self::P5 => "p5",
        }
    }
}

impl FromStr for TaskPriority {
    type Err = TaskPriorityError;

    /// Parses the exact lowercase name of a priority.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "p1" => Ok(Self::P1),
            "p2" => Ok(Self::P2),
            "p3" => Ok(Self::P3),
            "p4" => Ok(Self::P4),
            "p5" => Ok(Self::P5),
            _ => Err(TaskPriorityError),
        }
    }
}

impl fmt::Display for TaskPriority {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_priority() {
        for priority in [
            TaskPriority::P1,
            TaskPriority::P2,
            TaskPriority::P3,
            TaskPriority::P4,
            TaskPriority::P5,
        ] {
            assert_eq!(priority.as_str().parse::<TaskPriority>(), Ok(priority));
        }
    }

    #[test]
    fn rejects_other_names() {
        for raw in ["", "P1", "p0", "p6", "1", "high"] {
            assert_eq!(raw.parse::<TaskPriority>(), Err(TaskPriorityError), "{raw}");
        }
    }

    #[test]
    fn the_middle_is_the_default() {
        assert_eq!(TaskPriority::default(), TaskPriority::P3);
    }
}
