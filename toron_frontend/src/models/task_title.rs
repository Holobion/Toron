/// Longest accepted title, in characters.
pub const MAX_TITLE_LENGTH: usize = 200;

/// Title of a task: trimmed, between 1 and [`MAX_TITLE_LENGTH`] characters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskTitle(String);

/// Reason a raw value is not a valid [`TaskTitle`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskTitleError {
    Empty,
    TooLong { max: usize },
}

impl TaskTitle {
    /// Builds a [`TaskTitle`] from user input, trimming surrounding whitespace.
    ///
    /// Returns [`TaskTitleError::Empty`] when nothing remains after trimming, or
    /// [`TaskTitleError::TooLong`] when more than [`MAX_TITLE_LENGTH`] characters remain.
    pub fn parse(raw: &str) -> Result<Self, TaskTitleError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(TaskTitleError::Empty);
        }
        if trimmed.chars().count() > MAX_TITLE_LENGTH {
            return Err(TaskTitleError::TooLong {
                max: MAX_TITLE_LENGTH,
            });
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the title as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_the_title() {
        let title = TaskTitle::parse("  Acheter du pain \n").expect("valid title");
        assert_eq!(title.as_str(), "Acheter du pain");
    }

    #[test]
    fn rejects_empty_and_blank_titles() {
        assert_eq!(TaskTitle::parse(""), Err(TaskTitleError::Empty));
        assert_eq!(TaskTitle::parse(" \t "), Err(TaskTitleError::Empty));
    }

    #[test]
    fn accepts_the_maximum_length_and_rejects_one_more() {
        let longest = "é".repeat(MAX_TITLE_LENGTH);
        assert!(TaskTitle::parse(&longest).is_ok());
        assert_eq!(
            TaskTitle::parse(&format!("{longest}é")),
            Err(TaskTitleError::TooLong {
                max: MAX_TITLE_LENGTH
            })
        );
    }
}
