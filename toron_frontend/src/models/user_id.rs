use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Identifier of an account, as given by the backend: a UUID in lowercase hexadecimal.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UserId(String);

/// The raw value is not a UUID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidUserId;

impl UserId {
    /// Builds a [`UserId`] from `raw`, lowercasing it.
    ///
    /// Returns [`InvalidUserId`] unless `raw` is shaped like `8-4-4-4-12` hexadecimal digits.
    pub fn parse(raw: &str) -> Result<Self, InvalidUserId> {
        let lowered = raw.trim().to_ascii_lowercase();
        let groups: Vec<&str> = lowered.split('-').collect();
        let lengths = [8, 4, 4, 4, 12];
        let valid = groups.len() == lengths.len()
            && groups.iter().zip(lengths).all(|(group, length)| {
                group.len() == length && group.chars().all(|c| c.is_ascii_hexdigit())
            });
        if valid {
            Ok(Self(lowered))
        } else {
            Err(InvalidUserId)
        }
    }

    /// Returns the identifier as a UUID.
    pub fn as_uuid(&self) -> Uuid {
        Uuid::parse_str(&self.0).expect("the constructor only accepts UUIDs")
    }

    /// Returns the identifier as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for UserId {
    type Error = String;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw).map_err(|_| "expected a UUID".to_owned())
    }
}

impl From<UserId> for String {
    fn from(id: UserId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_and_lowercases_a_uuid() {
        let id = UserId::parse("0F8FAD5B-D9CB-469F-A165-70867728950E").expect("valid");
        assert_eq!(id.as_str(), "0f8fad5b-d9cb-469f-a165-70867728950e");
    }

    #[test]
    fn rejects_other_values() {
        for raw in [
            "",
            "abc",
            "0f8fad5b-d9cb-469f-a165-70867728950",
            "../../etc",
        ] {
            assert_eq!(UserId::parse(raw), Err(InvalidUserId), "{raw}");
        }
    }
}
