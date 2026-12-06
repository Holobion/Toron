//! `GET /.well-known/jwks.json`: the published key verifies tokens signed by the backend key.

mod support;

use axum::http::{Method, StatusCode};
use jsonwebtoken::{Algorithm, DecodingKey, Header, Validation, jwk::JwkSet as LibraryJwkSet};
use serde::{Deserialize, Serialize};
use serde_json::json;
use support::app::{memory_app, memory_app_with_key, send, token_key};

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[tokio::test]
async fn publishes_one_ed25519_signing_key() {
    let key = token_key();

    let (status, body) = send(
        &memory_app_with_key(key.clone()),
        Method::GET,
        "/.well-known/jwks.json",
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({ "keys": [{
            "kty": "OKP",
            "crv": "Ed25519",
            "x": key.public_jwk().x,
            "kid": key.key_id(),
            "alg": "EdDSA",
            "use": "sig",
        }] })
    );
}

#[tokio::test]
async fn a_token_signed_by_the_key_verifies_against_the_published_jwk() {
    let key = token_key();
    let (_, body) = send(
        &memory_app_with_key(key.clone()),
        Method::GET,
        "/.well-known/jwks.json",
        None,
    )
    .await;
    let published: LibraryJwkSet = serde_json::from_value(body).expect("jwk set");
    let mut header = Header::new(Algorithm::EdDSA);
    header.kid = Some(key.key_id().to_owned());
    let claims = Claims {
        sub: "user".into(),
        exp: 4_102_444_800,
    };
    let token = jsonwebtoken::encode(&header, &claims, key.encoding_key()).expect("token");

    let kid = jsonwebtoken::decode_header(&token)
        .expect("header")
        .kid
        .expect("kid");
    let jwk = published.find(&kid).expect("published key for the kid");
    let decoded = jsonwebtoken::decode::<Claims>(
        &token,
        &DecodingKey::from_jwk(jwk).expect("decoding key"),
        &Validation::new(Algorithm::EdDSA),
    )
    .expect("valid signature");

    assert_eq!(decoded.claims, claims);
}

#[tokio::test]
async fn a_token_of_another_key_does_not_verify() {
    let (_, body) = send(&memory_app(), Method::GET, "/.well-known/jwks.json", None).await;
    let published: LibraryJwkSet = serde_json::from_value(body).expect("jwk set");
    let other = token_key();
    let claims = Claims {
        sub: "user".into(),
        exp: 4_102_444_800,
    };
    let token = jsonwebtoken::encode(
        &Header::new(Algorithm::EdDSA),
        &claims,
        other.encoding_key(),
    )
    .expect("token");

    let result = jsonwebtoken::decode::<Claims>(
        &token,
        &DecodingKey::from_jwk(&published.keys[0]).expect("decoding key"),
        &Validation::new(Algorithm::EdDSA),
    );

    assert!(result.is_err());
}
