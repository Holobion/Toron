# ADR 0001: Own accounts with Ed25519-signed access tokens

- **Status:** accepted (Phase 3)
- **Date:** 2026-12-06
- **Roadmap:** open decision 3, "Authentication model"

## Context

Toron needs to know who a user is for three things:

1. the backend write API must only touch rows the caller owns;
2. the PowerSync service (Phase 4) must stream each user only their own
   buckets, and it verifies the client's token itself, against a JWKS URL;
3. the app is local-first, so a signed-in user who goes offline, closes the
   tab and comes back must find their data and not be signed out.

The two options in the roadmap were Toron's own accounts (email and password)
or an external identity provider (OIDC: Auth0, Keycloak, Supabase Auth, …).

## Decision

**Toron uses its own accounts**: an email and a password, stored by the
backend, with the password hashed by **Argon2id**. The backend is the token
issuer:

| Piece | Choice |
| --- | --- |
| Access token | JWT signed with **EdDSA (Ed25519)**, short-lived (15 minutes by default). Claims: `sub` (user id), `aud`, `iat`, `exp`; header `kid`. This is the token PowerSync expects. |
| Public keys | `GET /.well-known/jwks.json`, read by PowerSync through `JWKS_URI`. The `kid` is the RFC 7638 thumbprint of the key, so it changes only when the key changes. |
| Signing key | Loaded from configuration at startup (a PKCS#8 PEM file or variable); the backend refuses to start without one. Never committed; generated per environment. |
| Refresh token | Opaque random value, stored **hashed** (SHA-256) server-side, rotated on every use, revoked on sign-out; reuse of a rotated token revokes its whole family. |
| Account enumeration | No endpoint reveals whether an email is registered (same answers and comparable timing). |
| Rate limiting | Per client address on every `/api/auth/*` endpoint (sign-up, sign-in, refresh, sign-out), and per email on failed sign-ins. |

## Consequences

- No third-party service to run or pay for, and the Docker stack stays
  self-contained; the same accounts work for web, desktop and mobile builds.
- Toron is responsible for password storage, brute-force protection and,
  later, password reset and account deletion (Phase 12.5). There is no email
  verification yet: an account is usable right after sign-up.
- Ed25519 keys are small and fast, and signatures are deterministic. If a
  verifier ever needs RS256, a second key can be published in the same JWKS.
- Key rotation means publishing the next key in the JWKS before signing with
  it; the JWKS shape already allows several keys, the configuration does not
  yet (one key).
- An external provider can still be added later by trusting its JWKS in
  PowerSync and mapping its subject to a Toron user; the write API only relies
  on the verified `sub`.

## Alternatives considered

- **External identity provider (OIDC).** Less code for passwords and resets,
  social sign-in for free, but an extra service to deploy (or a cloud
  dependency), and offline-first refresh handling depends on the provider.
- **RS256 keys.** Universally supported, but keys are much larger and the
  pure-Rust RSA implementation is not constant-time; EdDSA is supported by
  PowerSync and by `jsonwebtoken`.
- **Server sessions instead of JWTs.** PowerSync verifies JWTs itself, so a
  token format it understands is needed anyway.
