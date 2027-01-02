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

Toron is an **early prototype**. Phases 1 (a local MVP in the browser), 2
(backend foundation), 3 (authentication), 4 (local-first synchronization) and 5
(plan the day) of the roadmap are done.

| Area | What exists today |
| --- | --- |
| Frontend | Dioxus 0.7 web app with a layered design (`models` → `services` → `repositories`). Tasks and activity entries are stored in a local SQLite database per signed-in user (PowerSync web SDK, validated again when read), survive a reload and work offline; local changes are uploaded to the backend with retries, and changes from other devices appear live. On first sign-in, data saved by earlier versions in the browser's `localStorage` can be imported. A global indicator shows whether the app is online, syncing or up to date, and each task shows its sync status. Sign-up (`/inscription`), sign-in (`/connexion`) and sign-out against the backend; every other page needs a signed-in user, and a new account starts with an empty list. Home page opening on the plan of the day (today's and late tasks, then the next seven days, sorted by date then priority), with one action to assign a task to today, and lists of the `En cours` and `À faire` tasks, the `Backlog` and the `Terminées` ones (friendly empty states, arrow-key navigation) whose checkboxes mark a task done or not, through a state shared by all views (Dioxus context); a search field over titles, descriptions and activity entries, which ignores accents and works offline; a floating "+" button adds a task from its title, with an optional date or time, into the backlog; an evening planning page (`/planification`) sorts new captures, decides on unfinished tasks, picks the tasks of the next day and its most important one, in a few presses that can be undone; tasks can be abandoned and resumed; a task or an idea can be marked "to deepen", which gives it a section on the home page and proposes it in the evening; browser notifications remind of tasks at their time and of the evening planning while the app is open in a tab; a task can have a deadline, a precise time or a time window, and a priority from P1 to P5, both edited from its detail view; each task has an activity log where entries are added; each task has its own page (`/tasks/:id`) with a "not found" page for unknown ids; a task can be deleted after a confirmation (soft delete); a task's title and description can be edited from its detail view; each task shows a status badge and can be moved from `À faire` to `En cours` to `Terminée` from its detail view; clicking a task (or pressing Enter) opens a detail view with its title, status and sync status. |
| Domain | `Task` with typed values (`TaskId`, `TaskTitle`, `TaskDescription`, `TaskStatus`, `TaskSchedule`, `TaskPriority`, `Timestamp`), soft delete (`deleted_at`) and a sync status; `Contribution` (activity entry); `DailyPlan` (the planning of one day) and `Reminder`; `TaskService` and `ContributionService` (with an injected `IdGenerator` and `Clock`) can list, create, edit, change the status of and delete tasks, and add activity entries (unit tested, used by the UI through a shared store). Rules: [data model](doc/DATA_MODEL.md). |
| Backend | Axum server layered like the frontend (`domain` → `services` → `repositories` → `routes`), with a typed configuration read from the environment (fails fast), `GET /api/health` (checks the database) and structured `tracing` logs. SQLx migrations create the `users`, `tasks`, `contributions`, `daily_plans` and `reminders` tables at startup. Write API: `PUT`, `PATCH` and `DELETE` on `/api/tasks/{id}` and `/api/contributions/{id}`, `PUT` and `PATCH` on `/api/daily-plans/{id}` and `PUT` on `/api/reminders/{id}`, with every request validated and authenticated: each user only writes their own rows. Accounts: `POST /api/auth/register` and `/api/auth/login` (Argon2id, rate limited, never revealing whether an address is registered) return a 15-minute access token signed by an Ed25519 key, whose public part is published at `GET /.well-known/jwks.json`, and an `HttpOnly` refresh cookie (`/api/auth/refresh` rotates it, `/api/auth/logout` revokes it; stored hashed, reuse revokes the session). See [doc/BACKEND.md](doc/BACKEND.md). |
| Database and sync | PostgreSQL 16 with logical replication: the backend migrations create the core tables and the `powersync` publication, `db/` creates the PowerSync replication role and storage database. The PowerSync service (`powersync/`) streams each user their own tasks, activity entries, daily plans and shown reminders (Sync Streams filtered on `owner_id`, authenticated with the backend's tokens); the whole Compose stack starts healthy. |
| Tooling | GitHub Actions: one workflow per crate (fmt, clippy, tests, WASM build, end-to-end tests with thirtyfour); release-please prepares the releases, which publish the Docker images to GHCR. See [doc/DEVOPS.md](doc/DEVOPS.md). |

### Known issues

- Standalone `dx serve` and PowerSync both use host port `8080`: stop one
  before starting the other, or pass `--port` to `dx serve`. The development
  Compose file avoids this by publishing the dev server on `8081`
  (`FRONTEND_DEV_PORT`).

## Getting started

### Run the frontend (recommended)

Requirements: Rust and Cargo, the `wasm32-unknown-unknown` target, the
Dioxus CLI (`dx`) and Node.js 22 with npm (to build the PowerSync bridge).

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install dioxus-cli --version 0.7.10 --locked
```

```bash
cd toron_frontend/powersync_bridge && npm ci && npm run build
```

```bash
cd toron_frontend && dx serve
```

The app opens at <http://localhost:8080> with live reload. Without the Compose
stack the app works offline from its local database; to sync during development,
start the stack and build the app with
`TORON_POWERSYNC_URL=http://localhost:8080 dx serve --port 8090` (the Compose
PowerSync service owns port `8080`). More details in
[doc/FRONTEND.md](doc/FRONTEND.md).

### Run the Docker stack

Requirements: [Docker](https://docs.docker.com/get-docker/) and
[Docker Compose](https://docs.docker.com/compose/) v2.22 or later.

```bash
cp .env.example .env
```

Generate the key that signs access tokens (once; it is never committed, see
[doc/BACKEND.md](doc/BACKEND.md#signing-key)):

```bash
mkdir -p secrets && openssl genpkey -algorithm ed25519 -out secrets/jwt_private_key.pem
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
- `powersync/` and `db/` changes restart their containers;
- `Cargo.toml`, `Cargo.lock` and `Dockerfile.dev` changes rebuild the image.

### Services and ports

| Service | Technology | Port | Role |
| --- | --- | --- | --- |
| `frontend` | Dioxus (Rust, WASM), Nginx in production | `8000` (production), `8081` (development, `FRONTEND_DEV_PORT`) | Web UI |
| `backend` | Axum (Rust) | `3000` | Health check (`/api/health`), accounts and tokens (`/api/auth/*`), JWKS, write API |
| `powersync` | PowerSync service `1.29.1` (pinned) | `8080` | Sync stream to clients (also behind Nginx at `/powersync/`) |
| `postgres` | PostgreSQL 16 with `wal_level=logical` | `5432` | Source database |

Ports can be changed in `.env` (see [.env.example](.env.example)).

### Container images

Production images of the frontend and the backend are published to the GitHub
Container Registry (`ghcr.io/holobion/toron-frontend`,
`ghcr.io/holobion/toron-backend`) at each release. Tags, triggers and
usage are described in [doc/DEVOPS.md](doc/DEVOPS.md#container-images).

## Development

Run the checks from `toron_frontend/` or `toron_backend/`. CI runs the same
commands on pull requests and pushes to `main` that touch the crate (see
[doc/DEVOPS.md](doc/DEVOPS.md#ci-workflows)):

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

End-to-end tests live in `e2e/` and need Chrome and a matching `chromedriver`
on the `PATH`, and a PostgreSQL database. They start the backend on port
`3000` and `dx serve` on port `8090` themselves (see
[doc/FRONTEND.md](doc/FRONTEND.md#end-to-end-tests)):

```bash
cd e2e && TORON_E2E_DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres cargo test
```

Commit messages, pull requests and releases follow
[CONTRIBUTING.md](CONTRIBUTING.md).

## Repository layout

```text
.
├── .github/workflows/ CI, releases and image publishing
├── db/               PostgreSQL initialization (PowerSync role and storage database)
├── doc/              About, roadmap and technical documentation
├── e2e/              End-to-end tests (Rust, thirtyfour)
├── helm/             Helm chart for Kubernetes
├── powersync/        PowerSync service configuration and Sync Streams
├── scripts/          Stack checks (check-sync.sh)
├── toron_frontend/   Dioxus app: models, services, repositories, components, views
├── toron_backend/    Axum backend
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
