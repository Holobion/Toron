use std::fmt;

/// Stable identifier of a contribution, never empty.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ContributionId(String);

/// Reason a raw value is not a valid [`ContributionId`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContributionIdError {
    Empty,
}

impl ContributionId {
    /// Builds a [`ContributionId`] from `raw`, which must contain at least one non-whitespace character.
    ///
    /// Returns [`ContributionIdError::Empty`] when `raw` is empty or only whitespace.
    pub fn parse(raw: &str) -> Result<Self, ContributionIdError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(ContributionIdError::Empty)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }
}

impl fmt::Display for ContributionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_identifiers() {
        assert_eq!(ContributionId::parse(" "), Err(ContributionIdError::Empty));
    }

    #[test]
    fn keeps_a_valid_identifier() {
        assert_eq!(
            ContributionId::parse(" c-1 ").expect("valid").to_string(),
            "c-1"
        );
    }
}
