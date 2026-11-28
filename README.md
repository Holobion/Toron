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
| Tooling | `cargo fmt`, `cargo clippy`, `cargo test` run locally; no CI pipeline and no end-to-end tests yet. |

### Known issues

- **The full Docker stack does not start yet**: PowerSync needs
  `powersync/powersync.yaml` and `powersync/sync_rules.yaml`, which are planned
  for Phase 4. Use the standalone frontend instead (see below).
- **Port 8080 is used twice**: the frontend dev server and PowerSync both
  default to it. Set `FRONTEND_DEV_PORT` (for example `8081`) in `.env` before
  using the development Compose file.
- The PowerSync image uses the `latest` tag instead of a pinned version.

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
| `frontend` | Dioxus (Rust, WASM), Nginx in production | `8000` (production), `8080` (development, `FRONTEND_DEV_PORT`) | Web UI |
| `backend` | Axum (Rust) | `3000` | Planned: write API, authentication, JWKS |
| `powersync` | PowerSync service | `8080` | Planned: sync stream to clients |
| `postgres` | PostgreSQL 16 with `wal_level=logical` | `5432` | Source database |

Ports can be changed in `.env` (see [.env.example](.env.example)).

## Development

Run the checks from `toron_frontend/` or `toron_backend/`:

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

```bash
cargo test
```

## Repository layout

```text
.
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
