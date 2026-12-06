use std::fmt;

/// Shortest password accepted for a new account, in characters (the backend limit).
pub const MIN_NEW_PASSWORD_LENGTH: usize = 12;
/// Longest accepted password, in characters (the backend limit).
pub const MAX_PASSWORD_LENGTH: usize = 128;

/// Reason a raw value is not an acceptable [`Password`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PasswordError {
    Empty,
    TooShort { min: usize },
    TooLong { max: usize },
}

/// A password typed by the user. It is never shown, logged or stored: its `Debug` output is redacted.
#[derive(Clone, Eq, PartialEq)]
pub struct Password(String);

impl Password {
    /// Builds the password of a new account: between [`MIN_NEW_PASSWORD_LENGTH`] and
    /// [`MAX_PASSWORD_LENGTH`] characters, kept as typed.
    ///
    /// Returns [`PasswordError`] when it is empty, too short or too long.
    pub fn parse_new(raw: &str) -> Result<Self, PasswordError> {
        let length = raw.chars().count();
        if length == 0 {
            return Err(PasswordError::Empty);
        }
        if length < MIN_NEW_PASSWORD_LENGTH {
            return Err(PasswordError::TooShort {
                min: MIN_NEW_PASSWORD_LENGTH,
            });
        }
        Self::parse_existing(raw)
    }

    /// Builds the password of an existing account: not empty and at most [`MAX_PASSWORD_LENGTH`] characters.
    ///
    /// Returns [`PasswordError`] when it is empty or too long.
    pub fn parse_existing(raw: &str) -> Result<Self, PasswordError> {
        let length = raw.chars().count();
        if length == 0 {
            return Err(PasswordError::Empty);
        }
        if length > MAX_PASSWORD_LENGTH {
            return Err(PasswordError::TooLong {
                max: MAX_PASSWORD_LENGTH,
            });
        }
        Ok(Self(raw.to_owned()))
    }

    /// Returns the password text, to send it to the backend.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_passwords_need_twelve_to_128_characters() {
        assert_eq!(Password::parse_new(""), Err(PasswordError::Empty));
        assert_eq!(
            Password::parse_new("short"),
            Err(PasswordError::TooShort { min: 12 })
        );
        assert!(Password::parse_new("douze-caract").is_ok());
        assert_eq!(
            Password::parse_new(&"p".repeat(129)),
            Err(PasswordError::TooLong { max: 128 })
        );
    }

    #[test]
    fn existing_passwords_only_need_one_character() {
        assert!(Password::parse_existing("x").is_ok());
        assert_eq!(Password::parse_existing(""), Err(PasswordError::Empty));
    }

    #[test]
    fn debug_output_is_redacted() {
        let password = Password::parse_existing("secret value").expect("valid");
        assert_eq!(format!("{password:?}"), "Password(<redacted>)");
    }
}
