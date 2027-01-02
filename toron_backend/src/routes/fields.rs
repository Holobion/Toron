use std::fmt::Display;

use serde::{Deserialize, Deserializer};

use crate::{
    domain::{Change, UserId},
    services::FieldError,
};

/// A nullable text field of a `PATCH` body: outer `None` when absent, inner `None` when `null`.
/// Use it with `#[serde(default, deserialize_with = "present")]`.
pub type NullableField = Option<Option<String>>;

/// Deserializes a [`NullableField`] that is present, `null` included.
///
/// Returns the deserializer's error when the value is neither text nor `null`.
pub fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<NullableField, D::Error> {
    Option::<String>::deserialize(deserializer).map(Some)
}

/// Collects every invalid field of a request body, so one response lists them all.
#[derive(Debug, Default)]
pub struct FieldErrors(Vec<FieldError>);

impl FieldErrors {
    /// Parses the required field `name`; records "is required" when it is absent.
    pub fn required<T, E: Display>(
        &mut self,
        name: &'static str,
        raw: Option<&str>,
        parse: impl FnOnce(&str) -> Result<T, E>,
    ) -> Option<T> {
        match raw {
            Some(raw) => self.optional(name, Some(raw), parse),
            None => {
                self.0.push(FieldError::new(name, "is required"));
                None
            }
        }
    }

    /// Parses the field `name` when it is present; records the reason when it is invalid.
    pub fn optional<T, E: Display>(
        &mut self,
        name: &'static str,
        raw: Option<&str>,
        parse: impl FnOnce(&str) -> Result<T, E>,
    ) -> Option<T> {
        match parse(raw?) {
            Ok(value) => Some(value),
            Err(error) => {
                self.0.push(FieldError::new(name, error));
                None
            }
        }
    }

    /// Parses the nullable field `name` into the change it asks for; records the reason when it is
    /// invalid.
    pub fn change<T, E: Display>(
        &mut self,
        name: &'static str,
        raw: &NullableField,
        parse: impl FnOnce(&str) -> Result<T, E>,
    ) -> Change<T> {
        match raw {
            None => Change::Keep,
            Some(None) => Change::Clear,
            Some(Some(raw)) => self
                .optional(name, Some(raw), parse)
                .map_or(Change::Keep, Change::Set),
        }
    }

    /// Checks the optional `owner_id` field: a client may send it (PowerSync uploads whole
    /// rows), but it must then be the authenticated user.
    pub fn owner(&mut self, raw: Option<&str>, owner: UserId) {
        if let Some(claimed) = self.optional("owner_id", raw, UserId::parse)
            && claimed != owner
        {
            self.0
                .push(FieldError::new("owner_id", "must be the signed-in user"));
        }
    }

    /// Returns `value` when no error was recorded, the collected errors otherwise.
    /// `value` is `None` only when a field failed, so its error is already recorded.
    pub fn finish<T>(self, value: Option<T>) -> Result<T, Vec<FieldError>> {
        match value {
            Some(value) if self.0.is_empty() => Ok(value),
            _ => Err(self.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TaskTitle;

    #[test]
    fn collects_missing_and_invalid_fields() {
        let mut errors = FieldErrors::default();
        assert!(errors.required("title", None, TaskTitle::parse).is_none());
        assert!(
            errors
                .required("name", Some(" "), TaskTitle::parse)
                .is_none()
        );
        assert!(errors.optional("other", None, TaskTitle::parse).is_none());
        assert_eq!(
            errors.finish(Some(())),
            Err(vec![
                FieldError::new("title", "is required"),
                FieldError::new("name", "must not be empty"),
            ])
        );
    }

    #[test]
    fn keeps_valid_values() {
        let mut errors = FieldErrors::default();
        let title = errors.required("title", Some(" Write "), TaskTitle::parse);
        assert_eq!(
            errors.finish(title).map(|title| title.as_str().to_owned()),
            Ok("Write".to_owned())
        );
    }
}
