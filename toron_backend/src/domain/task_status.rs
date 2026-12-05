use std::{fmt, str::FromStr};

use thiserror::Error;

/// Progress state of a task: `Backlog` (draft), then `Todo`, `Doing` and `Done`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskStatus {
    Backlog,
    Todo,
    Doing,
    Done,
}

/// Reason a raw value is not a valid [`TaskStatus`].
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("must be one of backlog, todo, doing, done")]
pub struct TaskStatusError;

impl TaskStatus {
    /// Returns the lowercase name used in the API and the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Done => "done",
        }
    }
}

impl FromStr for TaskStatus {
    type Err = TaskStatusError;

    /// Parses the exact lowercase name of a status.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "backlog" => Ok(Self::Backlog),
            "todo" => Ok(Self::Todo),
            "doing" => Ok(Self::Doing),
            "done" => Ok(Self::Done),
            _ => Err(TaskStatusError),
        }
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_status() {
        for status in [
            TaskStatus::Backlog,
            TaskStatus::Todo,
            TaskStatus::Doing,
            TaskStatus::Done,
        ] {
            assert_eq!(status.as_str().parse::<TaskStatus>(), Ok(status));
        }
    }

    #[test]
    fn rejects_unknown_or_capitalized_names() {
        assert_eq!("Done".parse::<TaskStatus>(), Err(TaskStatusError));
        assert_eq!("finished".parse::<TaskStatus>(), Err(TaskStatusError));
    }
}
