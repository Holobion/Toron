use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};

use crate::{domain::UserId, error::ApiError, routes::AppState};

/// Authorization scheme of access tokens.
const BEARER: &str = "bearer ";

/// The user a request is made for, proven by a valid access token in
/// `Authorization: Bearer <token>`. A handler taking it answers `401` to any request without
/// such a token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuthenticatedUser(pub UserId);

impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer_token(parts).ok_or(ApiError::MissingToken)?;
        state
            .auth
            .authenticate(token)
            .map(Self)
            .map_err(ApiError::InvalidToken)
    }
}

/// Returns the token of an `Authorization: Bearer` header (scheme case insensitive).
fn bearer_token(parts: &Parts) -> Option<&str> {
    let value = parts.headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let scheme = value.get(..BEARER.len())?;
    scheme
        .eq_ignore_ascii_case(BEARER)
        .then(|| value[BEARER.len()..].trim())
        .filter(|token| !token.is_empty())
}

#[cfg(test)]
mod tests {
    use axum::http::Request;

    use super::*;

    fn parts(authorization: Option<&str>) -> Parts {
        let mut builder = Request::builder();
        if let Some(value) = authorization {
            builder = builder.header(header::AUTHORIZATION, value);
        }
        builder.body(()).expect("request").into_parts().0
    }

    #[test]
    fn reads_a_bearer_token_whatever_the_scheme_case() {
        assert_eq!(
            bearer_token(&parts(Some("Bearer abc.def"))),
            Some("abc.def")
        );
        assert_eq!(bearer_token(&parts(Some("bearer  abc "))), Some("abc"));
    }

    #[test]
    fn ignores_missing_empty_and_other_schemes() {
        for value in [None, Some("Bearer "), Some("Basic dXNlcg=="), Some("Bear")] {
            assert_eq!(bearer_token(&parts(value)), None, "{value:?}");
        }
    }
}
