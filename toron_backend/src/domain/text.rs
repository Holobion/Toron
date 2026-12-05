use thiserror::Error;

/// Reason a raw value is not a valid piece of text.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum TextError {
    #[error("must not be empty")]
    Empty,
    #[error("must be at most {max} characters")]
    TooLong { max: usize },
}

/// Trims `raw` and checks its length in characters against `min_one` and `max`.
fn parse_text(raw: &str, min_one: bool, max: usize) -> Result<String, TextError> {
    let trimmed = raw.trim();
    if min_one && trimmed.is_empty() {
        return Err(TextError::Empty);
    }
    if trimmed.chars().count() > max {
        return Err(TextError::TooLong { max });
    }
    Ok(trimmed.to_owned())
}

/// Longest accepted task title, in characters.
pub const MAX_TITLE_LENGTH: usize = 200;
/// Longest accepted task description, in characters.
pub const MAX_DESCRIPTION_LENGTH: usize = 5000;
/// Longest accepted contribution content, in characters.
pub const MAX_CONTENT_LENGTH: usize = 5000;

/// Title of a task: trimmed, between 1 and [`MAX_TITLE_LENGTH`] characters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskTitle(String);

impl TaskTitle {
    /// Builds a [`TaskTitle`], trimming surrounding whitespace.
    ///
    /// Returns [`TextError::Empty`] or [`TextError::TooLong`] when the trimmed text is out of bounds.
    pub fn parse(raw: &str) -> Result<Self, TextError> {
        parse_text(raw, true, MAX_TITLE_LENGTH).map(Self)
    }

    /// Returns the title as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Description of a task: trimmed, at most [`MAX_DESCRIPTION_LENGTH`] characters, empty for none.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TaskDescription(String);

impl TaskDescription {
    /// Builds a [`TaskDescription`], trimming surrounding whitespace.
    ///
    /// Returns [`TextError::TooLong`] when the trimmed text is too long.
    pub fn parse(raw: &str) -> Result<Self, TextError> {
        parse_text(raw, false, MAX_DESCRIPTION_LENGTH).map(Self)
    }

    /// Returns the description as text (empty when the task has none).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Text of an activity entry: trimmed, between 1 and [`MAX_CONTENT_LENGTH`] characters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContributionContent(String);

impl ContributionContent {
    /// Builds a [`ContributionContent`], trimming surrounding whitespace.
    ///
    /// Returns [`TextError::Empty`] or [`TextError::TooLong`] when the trimmed text is out of bounds.
    pub fn parse(raw: &str) -> Result<Self, TextError> {
        parse_text(raw, true, MAX_CONTENT_LENGTH).map(Self)
    }

    /// Returns the content as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_trimmed_and_bounded() {
        assert_eq!(
            TaskTitle::parse("  Pain \n").expect("valid").as_str(),
            "Pain"
        );
        assert_eq!(TaskTitle::parse(" \t "), Err(TextError::Empty));
        assert!(TaskTitle::parse(&"é".repeat(MAX_TITLE_LENGTH)).is_ok());
        assert_eq!(
            TaskTitle::parse(&"é".repeat(MAX_TITLE_LENGTH + 1)),
            Err(TextError::TooLong {
                max: MAX_TITLE_LENGTH
            })
        );
    }

    #[test]
    fn description_may_be_empty_but_not_too_long() {
        assert_eq!(TaskDescription::parse("  ").expect("valid").as_str(), "");
        assert_eq!(
            TaskDescription::parse(&"a".repeat(MAX_DESCRIPTION_LENGTH + 1)),
            Err(TextError::TooLong {
                max: MAX_DESCRIPTION_LENGTH
            })
        );
    }

    #[test]
    fn content_is_trimmed_and_bounded() {
        assert_eq!(
            ContributionContent::parse(" avancé ")
                .expect("valid")
                .as_str(),
            "avancé"
        );
        assert_eq!(ContributionContent::parse(""), Err(TextError::Empty));
        assert!(ContributionContent::parse(&"a".repeat(MAX_CONTENT_LENGTH)).is_ok());
        assert!(ContributionContent::parse(&"a".repeat(MAX_CONTENT_LENGTH + 1)).is_err());
    }
}
