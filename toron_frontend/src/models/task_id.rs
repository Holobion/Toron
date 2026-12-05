use std::{fmt, str::FromStr};

/// Stable identifier of a task, never empty.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TaskId(String);

/// Reason a raw value is not a valid [`TaskId`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskIdError {
    Empty,
}

impl TaskId {
    /// Builds a [`TaskId`] from `raw`, which must contain at least one non-whitespace character.
    ///
    /// Returns [`TaskIdError::Empty`] when `raw` is empty or only whitespace.
    pub fn parse(raw: &str) -> Result<Self, TaskIdError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(TaskIdError::Empty)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }

    /// Returns the identifier as text.
    #[allow(dead_code, reason = "used by browser storage")]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("task id cannot be empty")
    }
}

impl FromStr for TaskId {
    type Err = TaskIdError;

    /// Parses a task id taken from a URL, with the same rules as [`TaskId::parse`].
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Self::parse(raw)
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_valid_identifier() {
        let id = TaskId::parse(" abc ").expect("valid id");
        assert_eq!(id.as_str(), "abc");
    }

    #[test]
    fn rejects_empty_identifiers() {
        assert_eq!(TaskId::parse("  "), Err(TaskIdError::Empty));
    }

    #[test]
    fn parses_from_a_url_segment() {
        assert_eq!(
            "task-3".parse::<TaskId>().expect("valid").as_str(),
            "task-3"
        );
        assert_eq!("".parse::<TaskId>(), Err(TaskIdError::Empty));
    }
}
