use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Request, rejection::JsonRejection},
    http::request::Parts,
};
use serde::de::DeserializeOwned;

use crate::error::ApiError;

/// JSON request body whose rejections (wrong content type, invalid JSON, wrong shape)
/// become [`ApiError::Malformed`].
#[derive(Debug)]
pub struct JsonBody<T>(pub T);

impl<S, T> FromRequest<S> for JsonBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        Json::<T>::from_request(request, state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|rejection: JsonRejection| ApiError::Malformed(rejection.body_text()))
    }
}

/// Record identifier taken from the last path segment and parsed with `parse`.
pub struct PathId<T>(pub T);

/// An identifier type that can be parsed from a path segment.
pub trait ParsePathId: Sized {
    /// Parses the raw segment, or returns why it is not a valid identifier.
    fn parse_segment(raw: &str) -> Result<Self, String>;
}

impl<S, T> FromRequestParts<S> for PathId<T>
where
    T: ParsePathId,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(raw) = Path::<String>::from_request_parts(parts, state)
            .await
            .map_err(|rejection| ApiError::Malformed(rejection.body_text()))?;
        T::parse_segment(&raw)
            .map(Self)
            .map_err(|reason| ApiError::Malformed(format!("path id {reason}")))
    }
}

macro_rules! path_id {
    ($($id:ty),*) => {$(
        impl ParsePathId for $id {
            fn parse_segment(raw: &str) -> Result<Self, String> {
                Self::parse(raw).map_err(|error| error.to_string())
            }
        }
    )*};
}

path_id!(
    crate::domain::TaskId,
    crate::domain::ContributionId,
    crate::domain::DailyPlanId,
    crate::domain::ReminderId
);
