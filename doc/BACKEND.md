# Backend development

The backend lives in `toron_backend/`. It is a Rust crate built on
[Axum](https://docs.rs/axum/latest/axum/), [SQLx](https://docs.rs/sqlx) and
[Tokio](https://tokio.rs/).

## Current state

The backend is a **placeholder**: `src/main.rs` only prints a message and
exits. There is no HTTP server, no database access and no authentication yet.
The crate already declares the dependencies the first stories will use:
`axum`, `sqlx`, `tokio`, `serde`, `serde_json` and `dotenvy`.

Work on the backend starts in Phase 2 of the [roadmap](ROADMAP.md).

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

## Planned structure

The backend mirrors the frontend layering so both sides stay easy to compare
(story 2.2):

```text
toron_backend/src/
├── main.rs          Startup: load config, run migrations, start the server
├── config.rs        Typed `Config` parsed from the environment (fails fast)
├── domain/          Validated types and enums (`TaskId`, `TaskTitle`, `TaskStatus`, …)
├── services/        Use cases, independent of HTTP and SQL
├── repositories/    SQLx implementations of the persistence traits
├── routes/          Axum handlers and extractors (`AuthenticatedUser`)
└── error.rs         Typed error enum mapped to HTTP responses
```

Rules that apply to every story:

- Strong typing at every boundary: newtypes for identifiers and validated
  values, enums for states, typed errors, no untyped JSON in the domain.
- Every external input is parsed and validated: HTTP bodies, environment
  variables, database rows.
- Every row carries an `owner_id`, and every query is filtered by the
  authenticated user (Phase 3).

## Planned endpoints

| Method and path | Purpose | Story |
| --- | --- | --- |
| `GET /api/health` | Status and version | 2.1 |
| `PUT`, `PATCH`, `DELETE /api/tasks/{id}` | Apply an uploaded task change | 2.5 |
| `PUT`, `PATCH`, `DELETE /api/contributions/{id}` | Apply an uploaded activity entry change | 2.5 |
| `POST /api/auth/register` | Create an account (Argon2 password hashing) | 3.2 |
| `POST /api/auth/login` | Sign in and receive an access token | 3.2 |
| `GET /.well-known/jwks.json` | Public signing keys for PowerSync | 3.1 |

In production, Nginx serves the frontend and proxies `/api/` to the backend
(see `toron_frontend/nginx.conf`).

## Configuration

The backend reads its configuration from environment variables, set by Docker
Compose from `.env` (see `.env.example`):

| Variable | Default | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | built from `POSTGRES_*` | PostgreSQL connection string |
| `PORT` | `3000` (`BACKEND_PORT`) | HTTP port the server listens on |
| `RUST_LOG` | `info` (`debug` in development) | Log level |

`BACKEND_PORT` changes the published host port, but the container still
exposes `3000`; keep `PORT` at `3000` inside the container until the
configuration is reworked in story 2.1.

## Run the backend

### Locally

Requirements: Rust and Cargo (edition 2024).

```bash
cd toron_backend && cargo run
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
[DevOps guide](DEVOPS.md#container-images)); until the API exists it only prints a
message and exits.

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

The same commands run in CI on pushes and pull requests that change
`toron_backend/` or the workflow file, through the Backend CI workflow
(`.github/workflows/backend.yml`).

Integration tests against a real PostgreSQL instance arrive with the database
schema (story 2.3).

## Open points

- The data model document referenced by story 2.3 (`doc/DATA_MODEL.md`) does
  not exist yet; the domain model section of the [roadmap](ROADMAP.md) is the
  reference until then.
- The auth model (own accounts or an external provider) is still an open
  decision in the roadmap.
- `nginx.conf` uses `proxy_pass http://backend:3000/;` with a trailing slash,
  which strips the `/api/` prefix: a request to `/api/health` reaches the
  backend as `/health`. Either the routes drop the `/api` prefix or the proxy
  keeps it; decide in story 2.1.
