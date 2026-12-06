use serde::{Deserialize, Serialize};

use crate::{
    auth::AccessToken,
    domain::{EmailAddress, Password, PasswordError},
    routes::fields::FieldErrors,
    services::FieldError,
};

/// Body of `POST /api/auth/register` and `POST /api/auth/login`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CredentialsRequest {
    email: Option<String>,
    password: Option<String>,
}

impl CredentialsRequest {
    /// Validates the body; `new_password` selects the sign-up password rule (length) instead of
    /// the sign-in one (non-empty).
    ///
    /// Returns every invalid field.
    pub fn into_credentials(
        self,
        new_password: bool,
    ) -> Result<(EmailAddress, Password), Vec<FieldError>> {
        let parse_password: fn(&str) -> Result<Password, PasswordError> = if new_password {
            Password::parse_new
        } else {
            Password::parse_existing
        };
        let mut errors = FieldErrors::default();
        let email = errors.required("email", self.email.as_deref(), EmailAddress::parse);
        let password = errors.required("password", self.password.as_deref(), parse_password);
        errors.finish(email.zip(password))
    }
}

/// How an access token is presented: always `Bearer`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum TokenType {
    Bearer,
}

/// Body answering a successful sign-in.
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    access_token: String,
    token_type: TokenType,
    /// Seconds until the access token expires.
    expires_in: u64,
    user_id: String,
}

impl From<AccessToken> for TokenResponse {
    fn from(token: AccessToken) -> Self {
        Self {
            access_token: token.expose().to_owned(),
            token_type: TokenType::Bearer,
            expires_in: token.expires_in.as_secs(),
            user_id: token.user_id.to_string(),
        }
    }
}
