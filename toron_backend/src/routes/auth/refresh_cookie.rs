use axum::http::{HeaderMap, HeaderValue, header::COOKIE};

use crate::{auth::RefreshToken, services::REFRESH_TOKEN_TTL};

/// Name of the cookie carrying the refresh token.
pub const REFRESH_COOKIE_NAME: &str = "toron_refresh";
/// The cookie is only sent to the account endpoints, never to the rest of the API.
const COOKIE_PATH: &str = "/api/auth";

/// Writes and reads the refresh token cookie: `HttpOnly` (scripts cannot read it),
/// `SameSite=Strict` (other sites cannot make the browser send it) and, unless turned off for
/// plain-HTTP tests, `Secure`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RefreshCookie {
    secure: bool,
}

impl RefreshCookie {
    pub fn new(secure: bool) -> Self {
        Self { secure }
    }

    /// Returns the refresh token of the request's cookies, or `None` when there is none or it
    /// is malformed.
    pub fn read(headers: &HeaderMap) -> Option<RefreshToken> {
        headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|cookies| cookies.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == REFRESH_COOKIE_NAME)
            .and_then(|(_, value)| RefreshToken::parse(value).ok())
    }

    /// Returns the `Set-Cookie` value storing `token` for [`REFRESH_TOKEN_TTL`].
    pub fn set(self, token: &RefreshToken) -> HeaderValue {
        self.header(token.expose(), REFRESH_TOKEN_TTL.num_seconds())
    }

    /// Returns the `Set-Cookie` value deleting the cookie.
    pub fn clear(self) -> HeaderValue {
        self.header("", 0)
    }

    fn header(self, value: &str, max_age: i64) -> HeaderValue {
        let secure = if self.secure { "; Secure" } else { "" };
        let cookie = format!(
            "{REFRESH_COOKIE_NAME}={value}; Max-Age={max_age}; Path={COOKIE_PATH}; HttpOnly; SameSite=Strict{secure}"
        );
        HeaderValue::from_str(&cookie).unwrap_or_else(|_| HeaderValue::from_static(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_a_restricted_cookie() {
        let token = RefreshToken::generate().expect("token");
        let cookie = RefreshCookie::new(true).set(&token);
        let text = cookie.to_str().expect("ascii");
        assert!(text.starts_with(&format!("toron_refresh={};", token.expose())));
        for attribute in [
            "Max-Age=2592000",
            "Path=/api/auth",
            "HttpOnly",
            "SameSite=Strict",
            "Secure",
        ] {
            assert!(text.contains(attribute), "{attribute} in {text}");
        }
        let plain = RefreshCookie::new(false).set(&token);
        assert!(!plain.to_str().expect("ascii").contains("Secure"));
    }

    #[test]
    fn clearing_expires_the_cookie() {
        let cookie = RefreshCookie::new(true).clear();
        assert!(
            cookie
                .to_str()
                .expect("ascii")
                .starts_with("toron_refresh=; Max-Age=0;")
        );
    }

    #[test]
    fn reads_the_token_among_other_cookies() {
        let token = RefreshToken::generate().expect("token");
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_str(&format!("theme=dark; toron_refresh={}", token.expose()))
                .expect("header"),
        );
        assert_eq!(RefreshCookie::read(&headers), Some(token));

        headers.insert(COOKIE, HeaderValue::from_static("toron_refresh=forged"));
        assert_eq!(RefreshCookie::read(&headers), None);
        assert_eq!(RefreshCookie::read(&HeaderMap::new()), None);
    }
}
