use serde::{Deserialize, Serialize};

/// Key type of an Ed25519 JSON Web Key (RFC 8037).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum KeyType {
    #[serde(rename = "OKP")]
    OctetKeyPair,
}

/// Curve of an Ed25519 JSON Web Key.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Curve {
    Ed25519,
}

/// Signature algorithm announced by the key.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum KeyAlgorithm {
    EdDSA,
}

/// Intended use of the key: signatures only.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum KeyUse {
    #[serde(rename = "sig")]
    Signature,
}

/// Public part of a signing key, as a JSON Web Key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PublicJwk {
    pub kty: KeyType,
    pub crv: Curve,
    /// Public key bytes, base64url without padding.
    pub x: String,
    /// Key id, carried in the header of every token this key signs.
    pub kid: String,
    pub alg: KeyAlgorithm,
    #[serde(rename = "use")]
    pub key_use: KeyUse,
}

/// Body of `GET /.well-known/jwks.json`: the keys that verify access tokens.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct JwkSet {
    pub keys: Vec<PublicJwk>,
}
