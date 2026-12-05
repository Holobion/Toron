/// Longest accepted contribution, in characters.
pub const MAX_CONTENT_LENGTH: usize = 5000;

/// Text of an activity entry: trimmed, between 1 and [`MAX_CONTENT_LENGTH`] characters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContributionContent(String);

/// Reason a raw value is not a valid [`ContributionContent`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContributionContentError {
    Empty,
    TooLong { max: usize },
}

impl ContributionContent {
    /// Builds a [`ContributionContent`] from user input, trimming surrounding whitespace.
    ///
    /// Returns [`ContributionContentError::Empty`] when nothing remains after trimming, or
    /// [`ContributionContentError::TooLong`] when more than [`MAX_CONTENT_LENGTH`] characters remain.
    pub fn parse(raw: &str) -> Result<Self, ContributionContentError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ContributionContentError::Empty);
        }
        if trimmed.chars().count() > MAX_CONTENT_LENGTH {
            return Err(ContributionContentError::TooLong {
                max: MAX_CONTENT_LENGTH,
            });
        }
        Ok(Self(trimmed.to_owned()))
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
    fn trims_the_content() {
        assert_eq!(
            ContributionContent::parse("  avancé \n")
                .expect("valid")
                .as_str(),
            "avancé"
        );
    }

    #[test]
    fn rejects_empty_content() {
        assert_eq!(
            ContributionContent::parse("  "),
            Err(ContributionContentError::Empty)
        );
    }

    #[test]
    fn rejects_content_over_the_limit() {
        let too_long = "a".repeat(MAX_CONTENT_LENGTH + 1);
        assert_eq!(
            ContributionContent::parse(&too_long),
            Err(ContributionContentError::TooLong {
                max: MAX_CONTENT_LENGTH
            })
        );
        assert!(ContributionContent::parse(&"a".repeat(MAX_CONTENT_LENGTH)).is_ok());
    }
}
