# Backend development

The backend lives in `toron_backend/`. It is a Rust crate built on
[Axum](https://docs.rs/axum/latest/axum/), [SQLx](https://docs.rs/sqlx) and
[Tokio](https://tokio.rs/).

## Current state

Phase 2 (backend foundation) is done:

- **Configuration** is parsed from the environment into a typed `Config` at
  startup; an invalid or missing value stops the process with a readable
  message (story 2.1).
- **`GET /api/health`** answers with the status and the crate version; every
  request is logged through `tracing` (story 2.1).
- **Layers** mirror the frontend (story 2.2): validated domain types,
  write use cases (`TaskService`, `ContributionService`), repository traits with
  an in-memory implementation, and a typed `ApiError` mapped to HTTP responses.
- **Database schema** (story 2.3): SQLx migrations create `users`, `tasks` and
  `contributions`; they run at startup, before the server listens. SQLx
  repositories implement the persistence traits, and the health endpoint
  checks the database.
- **Replication setup** (story 2.4): `db/` creates the PowerSync
  replication role, and a migration maintains the `powersync` publication on
  the synchronized tables.
- **Write API** (story 2.5): `PUT`, `PATCH` and `DELETE` for tasks and
  contributions, the endpoints PowerSync clients will upload local changes to
  (Phase 4). Every request body is validated into domain types.

Phase 3 (authentication and user isolation) is in progress. Toron uses its
own accounts (email and password, Argon2), see
[ADR 0001](adr/0001-authentication.md):

- **Signing key and JWKS** (story 3.1): the Ed25519 key that signs access
  tokens is loaded at startup (the backend refuses to start without it), and
  its public part is published at `GET /.well-known/jwks.json` for PowerSync.
  See [Signing key](#signing-key).
- **Accounts** (story 3.2): `POST /api/auth/register` and `POST
  /api/auth/login`, with Argon2id password hashing, validated email and
  password, rate limiting, and a 15-minute EdDSA access token. No answer
  reveals whether an email address has an account. See [Accounts](#accounts).

- **Protected API** (story 3.3): every write endpoint requires a valid access
  token (`Authorization: Bearer …`, read by the `AuthenticatedUser` extractor)
  and only touches rows owned by that user. See
  [Authentication of the write API](#authentication-of-the-write-api).

## Role in the architecture

Toron is local-first: clients read and write their own local database, and
PowerSync streams changes between devices. The backend does not serve reads to
the app. It has three jobs:

| Job | Consumer | Planned in |
| --- | --- | --- |
| **Write API**: receive local changes uploaded by clients, validate them and apply them to PostgreSQL | PowerSync client upload queue | Phase 2 (story 2.5), Phase 4 (4.4) |
| **Authentication**: accounts, sign-in, short-lived access tokens and refresh tokens | Frontend | Phase 3 |
| **JWKS**: publish the public keys that sign the tokens at `/.well-known/jwks.json` | PowerSync service (`JWKS_URI`) | Phase 3 (3.1) |

```text
Client (local DB) ──upload──► Backend (Axum) ──SQL──► PostgreSQL ──replication──► PowerSync ──stream──► Clients
                                    │                                                ▲
                                    └──────────── JWKS (token verification) ─────────┘
```

## Structure

The backend mirrors the frontend layering so both sides stay easy to compare:

```text
toron_backend/src/
├── main.rs          Startup: load config and signing key, run migrations, start the server
├── lib.rs           Library root, so integration tests reach every module
├── config/          Typed `Config` parsed from the environment (fails fast)
├── auth/            Signing key and JWKS, access tokens (`TokenIssuer`), Argon2 hashing, rate limiter
├── domain/          Validated types and enums (`TaskId`, `TaskTitle`, `TaskStatus`, `Timestamp`, …)
├── services/        Write use cases, independent of HTTP and SQL; injected `Clock`
├── repositories/    Persistence traits, in-memory store (`memory`), SQLx implementations
├── routes/          Axum handlers and request/response bodies
├── error.rs         `ApiError`, mapped to an HTTP status and a JSON body
├── telemetry.rs     `tracing` subscriber setup
└── healthcheck.rs   `toron_backend healthcheck`, used by the container health check
```

Dependencies point inwards: `routes` → `services` → `repositories` →
`domain`. Services hold their repositories as trait objects
(`Arc<dyn TaskRepository>`), so the same use cases run on PostgreSQL in
production and on `repositories::memory::MemoryStore` in tests.

### Domain types

| Type | Rule |
| --- | --- |
| `UserId`, `TaskId`, `ContributionId` | UUID, not nil |
| `DailyPlanId` | UUID derived from the owner and the day, see [DATA_MODEL.md](DATA_MODEL.md#derived-ids) |
| `ReminderId` | UUID derived from the owner, the task and the moment |
| `EmailAddress` | Trimmed and lowercased, at most 254 characters, `local@domain.tld` without spaces |
| `Password` | Exactly as typed (never trimmed); 12 to 128 characters for a new account, 1 to 128 to sign in; wiped from memory when dropped |
| `TaskTitle` | Trimmed, 1 to 200 characters |
| `TaskDescription` | Trimmed, 0 to 5000 characters |
| `ContributionContent` | Trimmed, 1 to 5000 characters |
| `TaskStatus` | `backlog`, `todo`, `doing` or `done` (exact lowercase) |
| `TaskSchedule` | `whenever`, `deadline:<date>`, `at:<local time>` or `window:<local time>/<local time>`, see [DATA_MODEL.md](DATA_MODEL.md#taskschedule) |
| `TaskPriority` | `p1` to `p5` (exact lowercase) |
| `LocalDate`, `LocalDateTime` | `YYYY-MM-DD` and `YYYY-MM-DDTHH:MM`, existing days from 1970 to 9999, no time zone |
| `Timestamp` | RFC 3339 with any offset, stored in UTC with microsecond precision (as `timestamptz`) |

The frontend still uses text ids and millisecond timestamps for its local
storage; the API expects UUIDs and RFC 3339 text, as described in
[DATA_MODEL.md](DATA_MODEL.md). The frontend converts when it starts uploading
(Phase 4).

### Errors

Every error response has the same JSON shape:

```json
{
  "error": "validation_failed",
  "message": "the request contains invalid fields",
  "fields": [{ "field": "title", "message": "must not be empty" }]
}
```

| `error` | Status | When |
| --- | --- | --- |
| `malformed_request` | 400 | The body is not JSON of the expected shape, or the path id is not a UUID |
| `validation_failed` | 422 | One or more fields break a domain rule (`fields` lists them all) |
| `not_found` | 404 | No active record has that id |
| `conflict` | 409 | The id is used by a deleted record, or one with another owner or task |
| `invalid_credentials` | 401 | Sign-in with an unknown address or a wrong password (one answer for both) |
| `unauthorized` | 401 | Missing, malformed, expired or wrongly signed access token |
| `too_many_requests` | 429 | Rate limit reached; the `Retry-After` header gives the delay in seconds |
| `internal` | 500 | Database failure; the cause is logged, never returned |

Rules that apply to every story:

- Strong typing at every boundary: newtypes for identifiers and validated
  values, enums for states, typed errors, no untyped JSON in the domain.
- Every external input is parsed and validated: HTTP bodies, environment
  variables, database rows.
- Every row carries an `owner_id`, and every write is filtered by the
  authenticated user, in the service and again in SQL.

## Endpoints

| Method and path | Purpose | Story |
| --- | --- | --- |
| `GET /api/health` | `200` `{"status": "ok", "version": "0.1.0", "database": "up"}`, or `503` with `"status": "unavailable", "database": "down"` | 2.1, 2.3 (done) |
| `PUT`, `PATCH`, `DELETE /api/tasks/{id}` | Apply an uploaded task change of the signed-in user (see [Write API](#write-api)) | 2.5, 3.3 (done) |
| `PUT`, `PATCH`, `DELETE /api/contributions/{id}` | Apply an uploaded activity entry change of the signed-in user | 2.5, 3.3 (done) |
| `PUT`, `PATCH /api/daily-plans/{id}` | Apply an uploaded daily plan change of the signed-in user | 5.9, 5.6 (done) |
| `PUT /api/reminders/{id}` | Record a reminder shown to the signed-in user | 5.5 (done) |
| `POST /api/auth/register` | Create an account (see [Accounts](#accounts)) | 3.2 (done) |
| `POST /api/auth/login` | Sign in: an access token, and the refresh cookie | 3.2, 3.5 (done) |
| `POST /api/auth/refresh` | Exchange the refresh cookie for a new access token (see [Refresh tokens](#refresh-tokens)) | 3.5 (done) |
| `POST /api/auth/logout` | Revoke the session of the refresh cookie and delete the cookie | 3.5 (done) |
| `GET /.well-known/jwks.json` | Public signing keys for PowerSync (see [Signing key](#signing-key)) | 3.1 (done) |

## Accounts

Toron has its own accounts ([ADR 0001](adr/0001-authentication.md)): an
email address and a password.

| Request | Body | Success | Errors |
| --- | --- | --- | --- |
| `POST /api/auth/register` | `email`, `password` (12 to 128 characters) | `202` with no body | `422` invalid fields, `429` |
| `POST /api/auth/login` | `email`, `password` | `200` `{"access_token": "eyJ…", "token_type": "Bearer", "expires_in": 900, "user_id": "…"}` and the refresh cookie | `401 invalid_credentials`, `422`, `429` |
| `POST /api/auth/refresh` | none (the cookie) | `200` with the same body, and a new cookie | `401 unauthorized` (and the cookie deleted), `429` |
| `POST /api/auth/logout` | none (the cookie) | `204`, cookie deleted | `429` |

**No answer reveals whether an address has an account.** Signing up with an
address that already has one answers the same `202`, after the same hashing
work, and changes nothing (the existing password keeps working); the client
signs in right after signing up, as the frontend does. Signing in with an
unknown address answers exactly like a wrong password, and still verifies a
decoy Argon2 hash so the timing is comparable.

**Passwords** are hashed with **Argon2id** (OWASP parameters: 19 MiB, 2
passes, 1 lane, random 16-byte salt) on a blocking thread, and stored as a PHC
string. They are never logged; `Password`, `PasswordDigest`, `AccessToken`,
`RefreshToken` and `EmailAddress` hide their value in `Debug` output (the address shows only its
domain).

**Access tokens** are JWTs signed with the [signing key](#signing-key):
header `alg: EdDSA` and `kid`; claims `sub` (the user id), `aud`
(`JWT_AUDIENCE`, default `toron`), `iat` and `exp` (`iat` plus `ACCESS_TOKEN_TTL_SECONDS`,
900 by default, at most 24 hours as PowerSync requires). The same token
authenticates the write API (story 3.3) and PowerSync (Phase 4).

**Rate limiting**, in memory (one backend instance):

| Limit | Default | Answer |
| --- | --- | --- |
| Requests to `/api/auth/*` per client address and minute | 30 (`AUTH_RATE_LIMIT_PER_MINUTE`) | `429` with `Retry-After` |
| Failed sign-ins per email address in 15 minutes | 10 | `429` with `Retry-After`, even with the right password, until the window ends |

The client address is the socket peer, or the `X-Real-IP` header set by Nginx
when `TRUST_PROXY_HEADERS=true` (Compose sets it). Only enable it when clients
cannot reach the backend without going through the proxy, otherwise they can
choose their own address. There is no email verification or password reset
yet (Phase 12.5).

### Refresh tokens

The access token lives 15 minutes and only in the client's memory. To get a
new one without asking for the password, sign-in also sets a **refresh
token** cookie:

```text
toron_refresh=<43 random base64url characters>; Max-Age=2592000; Path=/api/auth; HttpOnly; SameSite=Strict; Secure
```

- `HttpOnly`: page scripts cannot read it, so an XSS cannot steal it.
  `SameSite=Strict` and the `POST`-only endpoints keep other sites from using
  it. `Path=/api/auth`: it is never sent to the rest of the API.
  `Secure`: HTTPS only (browsers also accept it on `http://localhost` and
  `127.0.0.1`); set `REFRESH_COOKIE_SECURE=false` only for plain-HTTP setups
  on another host. Browsers silently drop a `Secure` cookie over plain HTTP
  off `localhost`, which signs users out on every reload; the backend logs a
  reminder at startup.
- **Stored hashed**: the `refresh_tokens` table keeps the SHA-256 digest of
  each token, never the token, so a leaked table cannot be replayed.
- **Rotated**: each refresh marks the token used and sets its successor
  (atomically, `UPDATE … WHERE rotated_at IS NULL`). A token lives 30 days
  (`REFRESH_TOKEN_TTL`) from its issue, so the session slides forward with
  use: a user who comes back after up to 30 days offline is still signed in.
- **Reuse detection**: the tokens of one sign-in form a family. Using a token
  again more than 30 seconds (`REFRESH_REUSE_GRACE`) after its rotation means
  it was copied: the whole family is revoked and both the thief and the user
  must sign in again. Inside those 30 seconds (two tabs refreshing at once),
  the second request gets an access token but no new cookie, since the
  browser already holds the successor.
- **Cleanup**: expired tokens are deleted at each sign-in.
- **Sign-out** revokes the family and deletes the cookie. Other sign-ins (other
  devices) are separate families and stay signed in.
- `401` on refresh means "sign in again"; the client must treat any other
  failure (offline, `5xx`) as temporary and keep the user signed in.

Example:

```bash
curl -X POST http://localhost:3000/api/auth/register -H 'Content-Type: application/json' \
  -d '{"email": "ada@example.org", "password": "correct horse battery"}'
```

```bash
curl -X POST http://localhost:3000/api/auth/login -H 'Content-Type: application/json' \
  -d '{"email": "ada@example.org", "password": "correct horse battery"}'
```

## Write API

The write API mirrors the three operations of a PowerSync upload queue
(`PUT` a whole record, `PATCH` some columns, `DELETE` a record). Ids are UUIDs
generated by the client, in the path. Timestamps are RFC 3339 text, returned in
UTC with microseconds (`2026-01-31T09:30:00.000000Z`).

| Request | Body | Success | Rules |
| --- | --- | --- | --- |
| `PUT /api/tasks/{id}` | `title`, `status`, `created_at`, `updated_at` required; `description` optional (absent or `null` = none); `schedule` and `priority` optional (absent or `null` = the stored value, `whenever` and `p3` for a new task); `abandoned_at`, `carried_from`, `triaged_at` and `to_deepen_since` optional; `owner_id` optional | `200` with the task | Creates a task of the caller, or replaces it when it is an active task of the caller; the stored `created_at` is kept. |
| `PATCH /api/tasks/{id}` | At least one of `title`, `description`, `status`, `schedule`, `priority`, `abandoned_at` (`null` resumes the task), `carried_from` (`null` forgets it), `triaged_at` (the latest wins), `to_deepen_since` (`null` removes the mark); optional `updated_at` (server time otherwise) | `200` with the task | Only an active task of the caller. |
| `DELETE /api/tasks/{id}` | none | `204` | Soft delete (`deleted_at` set) of the caller's task and its contributions; deleting a deleted task succeeds. |
| `PUT /api/contributions/{id}` | `task_id`, `content`, `created_at`, `updated_at` required; `owner_id` optional | `200` with the contribution | `task_id` must be an active task of the caller; an existing contribution keeps its owner and task. |
| `PATCH /api/contributions/{id}` | `content` required; optional `updated_at` | `200` with the contribution | Only an active contribution of the caller. |
| `DELETE /api/contributions/{id}` | none | `204` | Soft delete of the caller's contribution; deleting a deleted one succeeds. |
| `PUT /api/daily-plans/{id}` | `day`, `created_at`, `updated_at` required; `top_task_id`, `completed_at`, `owner_id` optional | `200` with the plan | The id must be the one [derived](DATA_MODEL.md#derived-ids) from the caller and `day`. `top_task_id` must be a task of the caller. Creates the plan, or merges into the stored one: a plan older than it completes it but does not replace its decisions. Simultaneous writes of a plan wait for each other. |
| `PATCH /api/daily-plans/{id}` | At least one of `top_task_id` (`null` removes it), `completed_at`; optional `updated_at` | `200` with the plan | Only a plan of the caller. Dates never go back, and a `top_task_id` chosen before the stored `updated_at` is ignored. |
| `PUT /api/reminders/{id}` | `due_at`, `shown_at` required; `task_id`, `owner_id` optional | `200` with the reminder | The id must be the one [derived](DATA_MODEL.md#derived-ids) from the caller, `task_id` and `due_at`. `task_id` must be a task of the caller. Recording it again keeps the earliest `shown_at`. Reminders of the caller shown more than 30 days ago are deleted. |

Validation follows [DATA_MODEL.md](DATA_MODEL.md) (trimmed texts, length
limits, lowercase status, `updated_at` not before `created_at`). A body with an
unknown field, a field of the wrong JSON type, invalid JSON or a missing
`Content-Type: application/json` is `400 malformed_request`; a body whose
fields break a rule is `422 validation_failed` with **every** invalid field
listed. A deleted record cannot be revived by `PUT` (`409 conflict`), and a
`PATCH` on it is `404 not_found`.

Example, with the `access_token` returned by `POST /api/auth/login`:

```bash
curl -X PUT http://localhost:3000/api/tasks/6f1c9a5e-7a43-4c1e-9d55-0d3c6f2a8b11 \
  -H "Authorization: Bearer $ACCESS_TOKEN" -H 'Content-Type: application/json' \
  -d '{"title": "Buy bread", "status": "todo",
       "created_at": "2026-01-31T09:30:00Z", "updated_at": "2026-01-31T09:30:00Z"}'
```

### Authentication of the write API

Every write endpoint takes the `AuthenticatedUser` extractor
(`routes/auth/authenticated_user.rs`): it reads `Authorization: Bearer
<token>` and verifies the token (EdDSA signature, our `kid`, audience, expiry
against the server clock). The verified `sub` is the **owner** of everything
the request touches; the body never chooses it.

| Request | Answer |
| --- | --- |
| No `Authorization` header, or another scheme | `401 unauthorized`, `WWW-Authenticate: Bearer` |
| Malformed, expired, wrongly signed, unknown `kid` or other audience | `401 unauthorized`, `WWW-Authenticate: Bearer error="invalid_token"`; the message says which (`the token has expired`, …) so the client knows to refresh |
| Body `owner_id` naming someone else | `422`, field `owner_id`: `must be the signed-in user` (PowerSync uploads whole rows, so `owner_id` may be sent, but only as the caller) |
| `PATCH` or `DELETE` on another user's id | `404 not_found`, as if it did not exist (no data or existence leaks) |
| `PUT` on another user's id | `409 conflict`, nothing changes |
| A contribution on another user's task | `422`, field `task_id` |

Ownership is checked twice: the services compare the stored owner with the
caller, and every `UPDATE` also filters on `owner_id` in SQL, so a mistake in
one layer does not let user A change user B's rows. Tests cover both the
in-memory store and PostgreSQL (`users_are_isolated`,
`claiming_another_owner_is_refused`, `tests/auth_guard.rs`).

The token is checked before the path and the body, so an unauthenticated
request always gets `401`, whatever else is wrong with it.

### The `/api` prefix

Every API route is served **under `/api` by the backend itself**, and Nginx
forwards `/api/…` unchanged (`proxy_pass http://backend:3000;`, without a
trailing URI, in `toron_frontend/nginx.conf`). The same URL therefore works
through Nginx (`http://localhost:8000/api/health`) and directly against the
backend (`http://localhost:3000/api/health`), and the backend stays free to
serve non-API paths such as `/.well-known/jwks.json` (Phase 3), which PowerSync
reads directly from `backend:3000`.

The previous `proxy_pass http://backend:3000/;` stripped the prefix, so a
request to `/api/health` reached the backend as `/health`.

## Database

### Schema

Migrations live in `toron_backend/migrations/` and follow
[DATA_MODEL.md](DATA_MODEL.md). They are embedded in the binary
(`sqlx::migrate!`) and applied by `main` at startup; SQLx records them in
`_sqlx_migrations`, so each runs once. A failed migration stops the process.

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `users` | `id uuid` PK, `created_at`, `updated_at` | `updated_at >= created_at` |
| `refresh_tokens` | `id uuid` PK, `family_id`, `user_id` → `users` (cascade), `token_hash bytea`, `created_at`, `expires_at`, `rotated_at`, `revoked_at` (nullable) | unique `token_hash` of 32 bytes (SHA-256), `expires_at > created_at`, indexes on `family_id` and `user_id`; **not published** to PowerSync |
| `credentials` | `user_id` PK → `users` (cascade), `email`, `password_hash`, `created_at`, `updated_at` | unique `email`, stored trimmed and lowercased; hash is an Argon2 PHC string; **not published** to PowerSync |
| `tasks` | `id uuid` PK, `owner_id` → `users`, `title`, `description` (default `''`), `status task_status` (default `backlog`), `schedule text` (default `whenever`), `priority task_priority` (default `p3`), `abandoned_at` (nullable), `carried_from date` (nullable), `triaged_at` (nullable), `to_deepen_since` (nullable), `created_at`, `updated_at`, `deleted_at` (nullable) | title 1–200 characters, description ≤ 5000, `schedule` in one of the four forms with existing dates and an end after its start, `updated_at >= created_at`, `UNIQUE (id, owner_id)`, index on `owner_id` |
| `contributions` | `id uuid` PK, `task_id`, `owner_id` → `users`, `content`, `created_at`, `updated_at`, `deleted_at` (nullable) | `(task_id, owner_id)` → `tasks (id, owner_id)` so an entry always has its task's owner, content 1–5000 characters, `updated_at >= created_at`, indexes on `(task_id, created_at)` and `owner_id` |
| `daily_plans` | `id uuid` PK, `owner_id` → `users`, `day date`, `top_task_id`, `completed_at` (nullable), `created_at`, `updated_at` | `UNIQUE (owner_id, day)`, `(top_task_id, owner_id)` → `tasks (id, owner_id)`, `updated_at >= created_at` |
| `reminders` | `id uuid` PK, `owner_id` → `users`, `task_id` (nullable), `due_at text`, `shown_at` | `due_at` is an existing local date and time, `(task_id, owner_id)` → `tasks (id, owner_id)`, index on `(owner_id, shown_at)` |

`task_status` (`backlog`, `todo`, `doing`, `done`) and `task_priority` (`p1` to
`p5`) are PostgreSQL enums. All timestamps are `timestamptz`. The checks repeat
the domain rules so that data written outside the backend cannot break them
either; rows read back are still validated into domain types (an invalid row is reported as `CorruptRow`).

Add a migration with a new timestamped file, for example
`migrations/20270101000000_add_reminders.sql`; never edit an applied one (SQLx
refuses to start when a checksum changes). Deployed instances update
themselves, so a migration must keep existing rows valid and older clients
working: see [the rules](DATA_MODEL.md#older-clients-and-existing-tasks).
`tests/postgres_schema.rs` upgrades databases filled by versions 0.1.0 and 0.1.1.

### Replication

PowerSync reads changes through PostgreSQL logical replication
(`wal_level=logical`, set by the Compose `postgres` command). Two pieces
prepare the database for it:

| Piece | Where | When it runs |
| --- | --- | --- |
| Replication role (`POWERSYNC_DB_USER`, default `powersync_role`) with `LOGIN REPLICATION BYPASSRLS` (as in the [PowerSync database setup guide](https://docs.powersync.com/installation/database-setup)), `CONNECT`, `USAGE` on `public` and `SELECT` on current and future tables | `db/01-powersync-role.sh` | By the postgres image, on the first start of an empty data volume |
| `powersync` publication on `users`, `tasks` and `contributions` | migration `20261205000002_powersync_publication.sql` | By the backend at startup, after the tables exist |
| PowerSync bucket storage database (`POWERSYNC_STORAGE_DB`, default `powersync_storage`) | `db/02-powersync-storage.sh` | By the postgres image, on the first start of an empty data volume |

Which published rows each client receives is decided by the Sync Streams in
`powersync/sync_rules.yaml` (see [DEVOPS.md](DEVOPS.md#powersync)): each user
gets only their own tasks and contributions.

The split is deliberate: `db/` runs before the backend has created any
table, so it cannot name them, while a migration runs right after the tables it
publishes and stays versioned with the schema. A later migration that adds a
synchronized table also adds it to the publication (`ALTER PUBLICATION
powersync SET TABLE …`). The publication lists tables explicitly rather than
`FOR ALL TABLES`, so `_sqlx_migrations` and future server-only tables are never
streamed to clients.

The role's password comes from `POWERSYNC_DB_PASSWORD` (default `powersync`;
set your own in `.env`), and Compose gives PowerSync
`PS_DATA_SOURCE_URI` with that role. PowerSync does not create the role or the
publication itself; its setup guide gives plain SQL. The script wraps that SQL
in `sh` only so the password comes from the environment instead of being
committed in a `.sql` file. It is idempotent, and running it again also applies
a changed `POWERSYNC_DB_PASSWORD`. To apply it to a volume that already existed
before it was added:

```bash
docker compose exec postgres /docker-entrypoint-initdb.d/01-powersync-role.sh
```

Check the result:

```bash
docker compose exec postgres psql -U postgres -d toron -c '\du powersync_role' -c '\dRp+ powersync'
```

### Repositories

`repositories/postgres/` implements the traits with runtime-checked SQLx
queries (`sqlx::query`, no `DATABASE_URL` needed to compile). Writes are
guarded in SQL: an upsert only replaces an active row of the same owner (and
task, for contributions), and deleting a task also marks its contributions as
deleted in the same transaction.

The connection has no TLS support yet: it targets the Compose network.
Production hardening is Phase 12.

## Configuration

The backend reads its configuration from environment variables when it starts
(`Config::from_env` in `src/config/`). A `.env` file in the working directory is
loaded first when present. Docker Compose sets the variables from the root
`.env` (see `.env.example`).

| Variable | Required | Default | Rule |
| --- | --- | --- | --- |
| `DATABASE_URL` | yes | (Compose builds it from `POSTGRES_*`) | `postgres://` or `postgresql://` URL with a host; never printed in logs |
| `PORT` | no | `3000` | Number from 1 to 65535 |
| `RUST_LOG` | no | `info` (`debug` in the development Compose file) | A valid `tracing` filter, such as `info` or `toron_backend=debug,tower_http=info` |
| `JWT_PRIVATE_KEY_FILE` | one of the two | (Compose: `/run/secrets/jwt_private_key`) | Path to the Ed25519 private key, PKCS#8 PEM |
| `JWT_PRIVATE_KEY` | one of the two | | The same PEM text, for platforms that inject secrets as variables; never printed |
| `JWT_AUDIENCE` | no | `toron` | `aud` claim of access tokens, 1 to 200 characters without spaces; must match PowerSync's `client_auth.audience` |
| `ACCESS_TOKEN_TTL_SECONDS` | no | `900` | Access token lifetime, 60 to 86400 |
| `AUTH_RATE_LIMIT_PER_MINUTE` | no | `30` | Requests to `/api/auth/*` per client address and minute, 1 to 100000 |
| `TRUST_PROXY_HEADERS` | no | `false` (`true` in Compose) | `true` or `false`: read the client address from `X-Real-IP` |
| `REFRESH_COOKIE_SECURE` | no | `true` (also passed by Compose) | `true` or `false`: mark the refresh cookie `Secure`; turn off only for plain HTTP on a host other than `localhost` |

Blank values count as unset. Any invalid value stops the process before it
listens, with a message such as `invalid configuration: PORT must be a number
between 1 and 65535, got "eighty"`.

Inside Compose the container always listens on `3000`; `BACKEND_PORT` only
changes the published host port.

### Signing key

Access tokens are JWTs signed with an **Ed25519** key (`alg: EdDSA`). The
backend loads the private key at startup from `JWT_PRIVATE_KEY_FILE` (a path)
or `JWT_PRIVATE_KEY` (the PEM text); exactly one must be set, and a missing,
unreadable or invalid key stops the process before it listens
(`invalid configuration: set JWT_PRIVATE_KEY_FILE …` or `cannot load the token
signing key: …`). The key never appears in logs: only its key id (`kid`) is
logged.

`GET /.well-known/jwks.json` publishes the public key (`Cache-Control:
public, max-age=300`):

```json
{ "keys": [{ "kty": "OKP", "crv": "Ed25519", "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
             "kid": "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k", "alg": "EdDSA", "use": "sig" }] }
```

The `kid` is the [RFC 7638](https://www.rfc-editor.org/rfc/rfc7638)
thumbprint of the key: every token carries it in its header, and it only
changes when the key changes. PowerSync reads this URL directly from
`backend:3000` (`JWKS_URI` in `.env`); it is not under `/api`.

**Never commit a private key.** `secrets/` and `*.pem` are ignored by Git.
Generate one key per environment, with OpenSSL:

```bash
mkdir -p secrets && openssl genpkey -algorithm ed25519 -out secrets/jwt_private_key.pem
```

or with the backend itself (no OpenSSL needed):

```bash
cd toron_backend && cargo run -- generate-key > ../secrets/jwt_private_key.pem
```

Docker Compose mounts `secrets/jwt_private_key.pem` (or the file named by
`JWT_PRIVATE_KEY_PATH` in `.env`) as the `jwt_private_key` secret at
`/run/secrets/jwt_private_key`. The production image runs as uid `1000`: the
file must be readable by that user (OpenSSL creates it with mode `600` for its
owner, which is enough when you are uid `1000`; otherwise `chmod 644` it on a
development machine, or give it to uid `1000`). In production, provide the key
through your platform's secret store, never through the image.

Changing the key invalidates every access token already issued (users get a
new one through their refresh token); PowerSync picks up the new JWKS within
its cache delay. Publishing an old and a new key side by side for a smooth
rotation is not supported yet.

### Logs

Logs are structured `tracing` events (level, target and key-value fields), for
example `INFO toron_backend: listening port=3000 version="0.1.0"`. Each HTTP
request gets a span with its method and URI (`tower_http::trace`); set
`RUST_LOG=toron_backend=debug,tower_http=debug` to see request timings.

### Container health check

The image has no HTTP client. `toron_backend healthcheck` calls
`GET /api/health` on `127.0.0.1:$PORT` and exits with `0` only on a `200`
answer; the Dockerfile `HEALTHCHECK` and the Compose `healthcheck` use it. The
development image (`cargo watch`) checks with `curl` instead.

## Run the backend

### Locally

Requirements: Rust and Cargo (edition 2024).

```bash
cd toron_backend && DATABASE_URL=postgres://postgres:postgres@localhost:5432/toron cargo run
```

Then check it answers:

```bash
curl http://localhost:3000/api/health
```

Once the database is used (Phase 2), a local PostgreSQL is needed; the easiest
way is the Compose `postgres` service:

```bash
docker compose up -d postgres
```

### With Docker

`toron_backend/Dockerfile` builds a release binary and runs it as a non-root
user on `debian:bookworm-slim`. `toron_backend/Dockerfile.dev` runs
`cargo watch -x run` for automatic recompilation. The production image is
published to `ghcr.io/holobion/toron-backend` (see the
[DevOps guide](DEVOPS.md#container-images)).

In the development Compose file, `toron_backend/src` is synced into the
container, and changes to `Cargo.toml`, `Cargo.lock` or `Dockerfile.dev`
rebuild the image:

```bash
docker compose -f docker-compose.yml -f docker-compose.dev.yml up --watch backend postgres
```

## Validate backend changes

From `toron_backend/`:

```bash
cargo fmt --check
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

`cargo test` runs the unit tests and the integration tests that use the
in-memory store. Tests that need PostgreSQL are marked `#[ignore]`: each uses
`#[sqlx::test]`, which creates a fresh database, applies the migrations and
drops it afterwards. Run them against any PostgreSQL where the user may create
databases, for example a throwaway container:

```bash
docker run -d --rm --name toron-test-pg -e POSTGRES_PASSWORD=postgres -p 55432:5432 postgres:16-alpine
```

```bash
DATABASE_URL=postgres://postgres:postgres@localhost:55432/postgres cargo test -- --include-ignored
```

The same commands run in CI on pull requests and pushes to `main` that change
`toron_backend/` or the workflow file, through the Backend CI workflow
(`.github/workflows/backend.yml`); CI starts a `postgres:16-alpine` service
container and always runs the ignored tests too.

## Open points

- Conflict resolution is "last upload wins" per record: the server does not
  compare `updated_at` with the stored value. PowerSync uploads each client's
  changes in order; revisit if concurrent edits from several devices need
  merging (Phase 4).
- Reads are not part of this API: clients read from their local database,
  synchronized by PowerSync (Phase 4).
