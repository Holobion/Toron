use std::fmt;

use thiserror::Error;
use zeroize::Zeroizing;

/// Shortest password accepted for a new account, in characters.
pub const MIN_NEW_PASSWORD_LENGTH: usize = 12;
/// Longest accepted password, in characters (bounds the hashing work).
pub const MAX_PASSWORD_LENGTH: usize = 128;

/// Reason a raw value is not an acceptable password.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum PasswordError {
    #[error("must not be empty")]
    Empty,
    #[error("must be at least {MIN_NEW_PASSWORD_LENGTH} characters")]
    TooShort,
    #[error("must be at most {MAX_PASSWORD_LENGTH} characters")]
    TooLong,
}

/// A password as typed by the user, kept exactly (never trimmed). Its memory is wiped when it
/// is dropped and its `Debug` output never shows it.
#[derive(Clone)]
pub struct Password(Zeroizing<String>);

impl Password {
    /// Builds the password of a new account: [`MIN_NEW_PASSWORD_LENGTH`] to
    /// [`MAX_PASSWORD_LENGTH`] characters.
    ///
    /// Returns [`PasswordError::Empty`], [`PasswordError::TooShort`] or
    /// [`PasswordError::TooLong`] otherwise.
    pub fn parse_new(raw: &str) -> Result<Self, PasswordError> {
        let length = raw.chars().count();
        if length == 0 {
            Err(PasswordError::Empty)
        } else if length < MIN_NEW_PASSWORD_LENGTH {
            Err(PasswordError::TooShort)
        } else {
            Self::parse_existing(raw)
        }
    }

    /// Builds a password typed to sign in: any non-empty text up to [`MAX_PASSWORD_LENGTH`]
    /// characters, so a change of the length rule never locks out existing accounts.
    ///
    /// Returns [`PasswordError::Empty`] or [`PasswordError::TooLong`] otherwise.
    pub fn parse_existing(raw: &str) -> Result<Self, PasswordError> {
        let length = raw.chars().count();
        if length == 0 {
            Err(PasswordError::Empty)
        } else if length > MAX_PASSWORD_LENGTH {
            Err(PasswordError::TooLong)
        } else {
            Ok(Self(Zeroizing::new(raw.to_owned())))
        }
    }

    /// Returns the password bytes, to be hashed or verified.
    pub fn expose(&self) -> &[u8] {
        self.0.as_bytes()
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
    fn a_new_password_needs_twelve_to_128_characters() {
        assert_eq!(Password::parse_new("").err(), Some(PasswordError::Empty));
        assert_eq!(
            Password::parse_new("elevenchars").err(),
            Some(PasswordError::TooShort)
        );
        assert!(Password::parse_new("twelve chars").is_ok());
        assert!(Password::parse_new(&"é".repeat(128)).is_ok());
        assert_eq!(
            Password::parse_new(&"a".repeat(129)).err(),
            Some(PasswordError::TooLong)
        );
    }

    #[test]
    fn a_sign_in_password_only_needs_to_be_non_empty_and_bounded() {
        assert!(Password::parse_existing("short").is_ok());
        assert_eq!(
            Password::parse_existing("").err(),
            Some(PasswordError::Empty)
        );
        assert_eq!(
            Password::parse_existing(&"a".repeat(129)).err(),
            Some(PasswordError::TooLong)
        );
    }

    #[test]
    fn keeps_surrounding_spaces_and_hides_the_value() {
        let password = Password::parse_existing("  secret  ").expect("valid");
        assert_eq!(password.expose(), b"  secret  ");
        assert_eq!(format!("{password:?}"), "Password(<redacted>)");
    }
}
