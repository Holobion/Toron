use super::{AuthError, RefreshError};
use crate::models::{AccessToken, EmailAddress, Password, Session, UserId};
use serde::{Deserialize, Serialize};

const REGISTER_PATH: &str = "/api/auth/register";
const LOGIN_PATH: &str = "/api/auth/login";
const REFRESH_PATH: &str = "/api/auth/refresh";
const LOGOUT_PATH: &str = "/api/auth/logout";

/// The result of a successful sign-in: who is signed in and the token proving it.
#[derive(Clone, Debug)]
pub struct SignedIn {
    pub session: Session,
    pub access_token: AccessToken,
}

/// A new access token obtained with the refresh cookie.
#[derive(Clone, Debug)]
pub struct Refreshed {
    pub user_id: UserId,
    pub access_token: AccessToken,
}

#[derive(Serialize)]
struct CredentialsBody<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct TokenBody {
    access_token: String,
    user_id: UserId,
}

/// Calls the account endpoints of the backend, on the same origin as the page.
#[derive(Clone, Debug)]
pub struct AuthClient {
    http: reqwest::Client,
    origin: String,
}

impl AuthClient {
    /// Builds a client for the backend served on the same origin as the page.
    pub fn for_current_origin() -> Self {
        Self {
            http: reqwest::Client::new(),
            origin: current_origin(),
        }
    }

    /// Creates an account, then signs in with it. The backend never says whether the address
    /// was already taken: in that case the sign-in fails with [`AuthError::InvalidCredentials`].
    ///
    /// Returns an [`AuthError`] when either request fails.
    pub async fn sign_up(
        &self,
        email: &EmailAddress,
        password: &Password,
    ) -> Result<SignedIn, AuthError> {
        let response = self
            .post_credentials(REGISTER_PATH, email, password)
            .await?;
        if response.status().as_u16() != 202 {
            return Err(failure(&response));
        }
        self.sign_in(email, password).await
    }

    /// Signs in with an existing account.
    ///
    /// Returns an [`AuthError`] when the request fails or the credentials are wrong.
    pub async fn sign_in(
        &self,
        email: &EmailAddress,
        password: &Password,
    ) -> Result<SignedIn, AuthError> {
        let response = self.post_credentials(LOGIN_PATH, email, password).await?;
        if response.status().as_u16() != 200 {
            return Err(failure(&response));
        }
        let body: TokenBody = response.json().await.map_err(|_| AuthError::Unexpected)?;
        Ok(SignedIn {
            session: Session {
                user_id: body.user_id,
                email: email.clone(),
            },
            access_token: AccessToken::new(body.access_token),
        })
    }

    /// Gets a new access token with the refresh cookie the browser holds (set at sign-in,
    /// `HttpOnly`, so this code never sees it); the backend rotates the cookie.
    ///
    /// Returns [`RefreshError::Expired`] when the backend refuses the cookie, and
    /// [`RefreshError::Unavailable`] when it cannot be reached or fails.
    pub async fn refresh(&self) -> Result<Refreshed, RefreshError> {
        let response = self
            .http
            .post(format!("{}{REFRESH_PATH}", self.origin))
            .send()
            .await
            .map_err(|_| RefreshError::Unavailable)?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(RefreshError::from_status(status));
        }
        let body: TokenBody = response
            .json()
            .await
            .map_err(|_| RefreshError::Unavailable)?;
        Ok(Refreshed {
            user_id: body.user_id,
            access_token: AccessToken::new(body.access_token),
        })
    }

    /// Asks the backend to revoke this browser's session and delete its refresh cookie.
    /// Best effort: offline, the cookie stays until it expires or the next sign-in replaces it.
    pub async fn sign_out(&self) {
        let _ = self
            .http
            .post(format!("{}{LOGOUT_PATH}", self.origin))
            .send()
            .await;
    }

    async fn post_credentials(
        &self,
        path: &str,
        email: &EmailAddress,
        password: &Password,
    ) -> Result<reqwest::Response, AuthError> {
        self.http
            .post(format!("{}{path}", self.origin))
            .json(&CredentialsBody {
                email: email.as_str(),
                password: password.expose(),
            })
            .send()
            .await
            .map_err(|_| AuthError::Unreachable)
    }
}

fn failure(response: &reqwest::Response) -> AuthError {
    let retry_after = response
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok());
    AuthError::from_status(response.status().as_u16(), retry_after)
}

/// Returns the origin (`scheme://host:port`) of the page, where the backend is served too.
#[cfg(target_arch = "wasm32")]
pub fn current_origin() -> String {
    web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .unwrap_or_default()
}

/// Returns the origin of the page; native builds have none yet, so a local default.
#[cfg(not(target_arch = "wasm32"))]
pub fn current_origin() -> String {
    "http://localhost:8080".to_owned()
}
