# Toron

Toron, from the French verb *toronner* (to twist strands into a rope), is a
local-first organization app that helps you weave the main thread of your life:
capture quickly, plan at the right moment, focus on one task at a time and keep
a calm overview of what is coming.

- **Why and how:** [About Toron](doc/ABOUT.md), the vision and philosophy.
- **What comes next:** [Roadmap](doc/ROADMAP.md), the step-by-step plan.
- **Everything else:** the [documentation index](doc/README.md) points to the
  right guide for each need.

## Status

Toron is an **early prototype**. Work is on Phase 0 of the roadmap (stabilize
the foundation), on the way to v0.1, a local MVP.

| Area | What exists today |
| --- | --- |
| Frontend | Dioxus 0.7 web app with a layered design (`models` → `services` → `repositories`). Tasks come from an in-memory mock repository with seed data. Task list with read-only checkboxes; clicking a task (or pressing Enter) opens a detail view with its title, completion and sync status. |
| Domain | `Task` (title, `completed` flag, timestamps, sync status) and `NewTask`; `TaskService` can list, create, rename, complete and delete tasks (unit tested, not yet wired to the UI). |
| Backend | Rust crate with Axum, SQLx and Tokio dependencies; `main.rs` is still a placeholder, there is no API yet. |
| Database and sync | PostgreSQL and PowerSync services are declared in Docker Compose, but their configuration (`powersync/`, `init-db/`) does not exist yet. |
| Tooling | GitHub Actions run one workflow per crate, only when the crate or its workflow file changes: [Frontend CI](.github/workflows/frontend.yml) (`cargo fmt`, `cargo clippy`, `cargo test`, WASM `dx build`) and [Backend CI](.github/workflows/backend.yml) (`cargo fmt`, `cargo clippy`, `cargo test`); no end-to-end tests yet. |

### Known issues

- **The full Docker stack does not start yet**: PowerSync needs
  `powersync/powersync.yaml` and `powersync/sync_rules.yaml`, which are planned
  for Phase 4. Use the standalone frontend instead (see below).
- Standalone `dx serve` and PowerSync both use host port `8080`: stop one
  before starting the other, or pass `--port` to `dx serve`. The development
  Compose file avoids this by publishing the dev server on `8081`
  (`FRONTEND_DEV_PORT`).

## Getting started

### Run the frontend (recommended)

Requirements: Rust and Cargo, the `wasm32-unknown-unknown` target and the
Dioxus CLI (`dx`).

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install dioxus-cli
```

```bash
cd toron_frontend && dx serve
```

The app opens at <http://localhost:8080> with live reload. More details in
[doc/FRONTEND.md](doc/FRONTEND.md).

### Run the Docker stack (not functional yet)

Requirements: [Docker](https://docs.docker.com/get-docker/) and
[Docker Compose](https://docs.docker.com/compose/) v2.22 or later.

```bash
cp .env.example .env
```

Production mode, frontend served by Nginx:

```bash
docker compose up -d
```

Development mode, with file sync and live reload through `docker compose watch`
(see [docker-compose.dev.yml](docker-compose.dev.yml)):

```bash
docker compose -f docker-compose.yml -f docker-compose.dev.yml up --watch
```

In development mode:

- `toron_frontend/src` and `toron_frontend/Dioxus.toml` are synced into the
  Dioxus dev server;
- `toron_backend/src` is synced and recompiled with `cargo-watch`;
- `powersync/` and `init-db/` changes restart their containers;
- `Cargo.toml`, `Cargo.lock` and `Dockerfile.dev` changes rebuild the image.

### Services and ports

| Service | Technology | Port | Role |
| --- | --- | --- | --- |
| `frontend` | Dioxus (Rust, WASM), Nginx in production | `8000` (production), `8081` (development, `FRONTEND_DEV_PORT`) | Web UI |
| `backend` | Axum (Rust) | `3000` | Planned: write API, authentication, JWKS |
| `powersync` | PowerSync service `1.29.1` (pinned) | `8080` | Planned: sync stream to clients |
| `postgres` | PostgreSQL 16 with `wal_level=logical` | `5432` | Source database |

Ports can be changed in `.env` (see [.env.example](.env.example)).

### Container images

Each CI workflow ends with a `Docker image` job that builds the crate's
production image and publishes it to the GitHub Container Registry. The job
only runs once every check of its workflow has passed (fmt, clippy, tests, and
the WASM build for the frontend), so an image is never built from failing code:

| Image | Built from | Workflow |
| --- | --- | --- |
| `ghcr.io/holobion/toron-frontend` | `toron_frontend/Dockerfile` (WASM bundle served by Nginx) | [Frontend CI](.github/workflows/frontend.yml) |
| `ghcr.io/holobion/toron-backend` | `toron_backend/Dockerfile` (placeholder binary for now) | [Backend CI](.github/workflows/backend.yml) |

| Event | Result |
| --- | --- |
| Push to `main` | Images pushed with tags `latest` and `sha-<short sha>` |
| Tag `vX.Y.Z` | Images pushed with tags `X.Y.Z` and `X.Y` |
| Pull request | Images built only, nothing pushed |
| Push to another branch | Checks only, no image |

A push or pull request only starts the workflow of a crate whose files
(`toron_frontend/**` or `toron_backend/**`) or workflow file changed; a
documentation-only change runs nothing. Version tags always run both
workflows.

The workflows can also be started by hand from the Actions tab. Pull an image
with:

```bash
docker pull ghcr.io/holobion/toron-frontend:latest
```

New packages are private by default; change their visibility in the
package settings on GitHub if they should be public. The frontend image's Nginx
proxies `/api/` and `/powersync/` to the `backend` and `powersync` hosts, so it
is meant to run inside the Compose network, next to those services.

## Development

Run the checks from `toron_frontend/` or `toron_backend/`. CI runs the same
commands on pushes and pull requests that touch the crate, one workflow per
crate ([frontend.yml](.github/workflows/frontend.yml),
[backend.yml](.github/workflows/backend.yml)):

```bash
cargo fmt --check
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

The frontend also needs a WASM build check, from `toron_frontend/`:

```bash
dx build --platform web
```

## Repository layout

```text
.
├── .github/workflows/ CI and image publishing (frontend, backend)
├── doc/              About, roadmap and technical documentation
├── toron_frontend/   Dioxus app: models, services, repositories, components, views
├── toron_backend/    Axum backend (placeholder)
├── docker-compose.yml
├── docker-compose.dev.yml
└── .env.example
```

## Technical stack

| Layer | Today | Planned |
| --- | --- | --- |
| Frontend | Rust, [Dioxus](https://dioxuslabs.com/) 0.7, Dioxus components, Tailwind | [PowerSync Rust SDK](https://docs.powersync.com/client-sdks/reference/rust) for local storage and sync |
| Backend | Rust, [Axum](https://docs.rs/axum/latest/axum/), SQLx, Tokio (dependencies only) | REST write API, JWT and JWKS authentication |
| Sync | — | [PowerSync](https://docs.powersync.com/intro/powersync-overview) |
| Database | PostgreSQL 16 (Docker) | Schema migrations and sync rules |
| CI / CD | Docker and Docker Compose | GitHub Actions: format, lint, tests, WASM build, end-to-end tests |

## License

Toron is released under the [Mozilla Public License 2.0](LICENSE).
