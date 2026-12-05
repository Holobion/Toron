#![allow(dead_code, reason = "wired to the UI by the edit story")]

/// Longest accepted description, in characters.
pub const MAX_DESCRIPTION_LENGTH: usize = 5000;

/// Description of a task: trimmed, at most [`MAX_DESCRIPTION_LENGTH`] characters, possibly empty.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TaskDescription(String);

/// Reason a raw value is not a valid [`TaskDescription`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskDescriptionError {
    TooLong { max: usize },
}

impl TaskDescription {
    /// Builds a [`TaskDescription`] from user input, trimming surrounding whitespace.
    ///
    /// Returns [`TaskDescriptionError::TooLong`] when more than [`MAX_DESCRIPTION_LENGTH`] characters remain.
    pub fn parse(raw: &str) -> Result<Self, TaskDescriptionError> {
        let trimmed = raw.trim();
        if trimmed.chars().count() > MAX_DESCRIPTION_LENGTH {
            return Err(TaskDescriptionError::TooLong {
                max: MAX_DESCRIPTION_LENGTH,
            });
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the description as text (empty when the task has none).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_an_empty_description() {
        let description = TaskDescription::parse("   ").expect("valid description");
        assert_eq!(description.as_str(), "");
    }

    #[test]
    fn trims_the_description() {
        let description = TaskDescription::parse(" détails ").expect("valid description");
        assert_eq!(description.as_str(), "détails");
    }

    #[test]
    fn rejects_descriptions_over_the_limit() {
        let too_long = "a".repeat(MAX_DESCRIPTION_LENGTH + 1);
        assert_eq!(
            TaskDescription::parse(&too_long),
            Err(TaskDescriptionError::TooLong {
                max: MAX_DESCRIPTION_LENGTH
            })
        );
    }
}
