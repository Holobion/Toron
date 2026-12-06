//! Sign-up and sign-in scenarios, run against the in-memory store and against PostgreSQL.

use axum::{
    Router,
    http::{Method, StatusCode},
};
use jsonwebtoken::dangerous::insecure_decode;
use serde_json::{Value, json};
use toron_backend::auth::AccessClaims;
use uuid::Uuid;

use super::app::{json_request, send};

pub const PASSWORD: &str = "correct horse battery";

/// A new, unique email address.
pub fn new_email() -> String {
    format!("user-{}@example.org", Uuid::new_v4().simple())
}

fn credentials(email: &str, password: &str) -> Value {
    json!({ "email": email, "password": password })
}

/// Registers `email` with `password` and returns the status.
pub async fn register(app: &Router, email: &str, password: &str) -> StatusCode {
    let (status, body) = send(
        app,
        Method::POST,
        "/api/auth/register",
        Some(credentials(email, password)),
    )
    .await;
    if status == StatusCode::ACCEPTED {
        assert_eq!(body, Value::Null, "the answer carries nothing to compare");
    }
    status
}

/// Builds a sign-in request.
pub fn login_request(email: &str, password: &str) -> axum::http::Request<axum::body::Body> {
    json_request(
        Method::POST,
        "/api/auth/login",
        Some(credentials(email, password)),
    )
}

/// Signs in and returns the status and body.
pub async fn login(app: &Router, email: &str, password: &str) -> (StatusCode, Value) {
    send(
        app,
        Method::POST,
        "/api/auth/login",
        Some(credentials(email, password)),
    )
    .await
}

/// A signed-in user: their access token and id.
#[derive(Clone, Debug)]
pub struct User {
    pub token: String,
    pub id: String,
}

/// Registers a new account and signs in.
pub async fn signed_up_user(app: &Router) -> User {
    let email = new_email();
    assert_eq!(register(app, &email, PASSWORD).await, StatusCode::ACCEPTED);
    let (status, body) = login(app, &email, PASSWORD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    User {
        token: body["access_token"].as_str().expect("token").to_owned(),
        id: body["user_id"].as_str().expect("user id").to_owned(),
    }
}

/// Sign up then sign in returns a bearer token for the new user, with PowerSync claims.
pub async fn sign_up_then_sign_in(app: &Router) {
    let email = new_email();
    assert_eq!(register(app, &email, PASSWORD).await, StatusCode::ACCEPTED);

    let (status, body) = login(app, &email.to_uppercase(), PASSWORD).await;

    assert_eq!(status, StatusCode::OK, "the address is case insensitive");
    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["expires_in"], 900);
    let user_id = body["user_id"].as_str().expect("user id");
    Uuid::parse_str(user_id).expect("uuid");
    let claims = insecure_decode::<AccessClaims>(body["access_token"].as_str().expect("token"))
        .expect("jwt")
        .claims;
    assert_eq!(claims.sub, user_id);
    assert_eq!(claims.aud, "toron");
    assert_eq!(claims.exp - claims.iat, 900);
}

/// A second sign-up with a known address answers exactly like the first one and changes
/// nothing: the first password still works, the second does not.
pub async fn sign_up_does_not_reveal_a_known_address(app: &Router) {
    let email = new_email();
    assert_eq!(register(app, &email, PASSWORD).await, StatusCode::ACCEPTED);

    assert_eq!(
        register(app, &email, "another long password").await,
        StatusCode::ACCEPTED
    );

    assert_eq!(login(app, &email, PASSWORD).await.0, StatusCode::OK);
    assert_eq!(
        login(app, &email, "another long password").await.0,
        StatusCode::UNAUTHORIZED
    );
}

/// A wrong password and an unknown address get the same answer.
pub async fn sign_in_does_not_reveal_a_known_address(app: &Router) {
    let email = new_email();
    register(app, &email, PASSWORD).await;

    let wrong_password = login(app, &email, "not the password").await;
    let unknown_address = login(app, &new_email(), PASSWORD).await;

    assert_eq!(wrong_password.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        wrong_password.1,
        json!({ "error": "invalid_credentials", "message": "invalid email or password" })
    );
    assert_eq!(wrong_password, unknown_address);
}
