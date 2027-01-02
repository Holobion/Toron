# Frontend development

## Prerequisites

For standalone frontend development, install:

- Rust and Cargo;
- the WebAssembly target: `wasm32-unknown-unknown`;
- the Dioxus CLI (`dx`);
- Node.js 22 and npm, to build the PowerSync bridge (see [Local database and synchronization](#local-database-and-synchronization)).

From the repository root, enter the frontend directory:

```bash
cd toron_frontend
```

## Run the frontend locally

Build the PowerSync bridge once (and again after changing `powersync_bridge/`):

```bash
cd powersync_bridge && npm ci && npm run build && cd ..
```

It writes the generated `assets/powersync/` folder (ignored by Git), which the
app loads at run time.

Start the Dioxus web development server with live reload:

```bash
dx serve
```

The application is available at `http://localhost:8080` by default. To bind
the server to another interface or port, use the corresponding Dioxus CLI
options. The web platform is selected by default through `Cargo.toml`.

To run the desktop build instead:

```bash
dx serve --platform desktop
```

Tailwind needs no separate install: since Dioxus 0.7, `dx serve` detects
`tailwind.css` next to `Cargo.toml` and compiles it automatically.

Signing up and in needs the backend: `dx serve` forwards `/api/*` to
`http://localhost:3000` (the `[[web.proxy]]` entry of `Dioxus.toml`), so the
page and the API share one origin, like behind nginx in the container image.
Start the backend first (see [BACKEND.md](BACKEND.md)), for example with
`docker compose up -d postgres backend` from the repository root.

## Dioxus components

Before creating a custom frontend component, check whether the Dioxus
component registry already provides the required UI pattern:

```bash
dx components list
dx components add <component-name>
```

Prefer the generated component when it satisfies the use case. Create a
custom component only when no suitable registry component exists or when the
application-specific behavior cannot be expressed by the generated one.

Generated components live in `src/components/<name>/` (currently `badge`,
`button` and `card`) and are kept as close to upstream as possible. Their theme
variables come from `assets/dx-components-theme.css`, which `main.rs` links
once. Because the library exposes variants the app does not use yet, these
modules carry `#[allow(dead_code)]` in `components/mod.rs`. The
`dioxus-primitives` git dependency is pinned to a commit (`rev`) so updates
are explicit; `Cargo.lock` is committed and CI builds with `--locked`.

## Validate frontend changes

Run formatting, unit tests and compilation checks from `toron_frontend`:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
dx build --platform web
```

The Frontend CI workflow (`.github/workflows/frontend.yml`) runs the same
checks on pull requests and pushes to `main` that change `toron_frontend/` or the
workflow file, with Dioxus CLI `0.7.10` installed through `cargo-binstall`.
Keep `DIOXUS_CLI_VERSION` in the workflow and the Dockerfiles aligned with the
`dioxus` version in `Cargo.lock`; `dx` warns when they differ.

The task service tests use the in-memory repository and do not require the
backend, PostgreSQL or PowerSync services.

## End-to-end tests

`e2e/` is a separate Rust crate that drives Chrome through WebDriver with
[thirtyfour](https://crates.io/crates/thirtyfour). Requirements: Chrome, a
`chromedriver` of the same major version, `dx`, and a PostgreSQL database for
the backend. Run it from `e2e/`:

```bash
TORON_E2E_DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres cargo test
```

`TestApp::start()` starts the backend (`cargo run` of `toron_backend` on port
`3000`, where `dx serve` proxies `/api`, with a signing key generated for the
run and kept only in the backend's environment), `dx serve` for
`toron_frontend` and `chromedriver`,
opens a headless Chrome session, and stops these processes when the test ends,
even after a panic. Each process runs in its own process group, and the whole
group is stopped (SIGTERM, then SIGKILL after 3 seconds), so Chrome and the
compiler processes never outlive a test. The harness therefore runs on Linux
and macOS only.

- Before starting a process, the harness checks that its port is free and stops
  with a `PortInUse` error naming the port otherwise (for example, a leftover
  `dx serve`).
- If `dx serve` or chromedriver exits before listening, the run fails at once
  with `ProcessExited` instead of waiting for the timeout.
- Only one `TestApp` runs at a time in a test binary; other tests wait for it,
  so tests never share or fight over ports and build outputs.
- The first page load is retried, navigation included, until the app has
  compiled or the startup timeout expires. A selector that never matches
  therefore fails only after that timeout; lower
  `TORON_E2E_STARTUP_TIMEOUT_SECS` locally once the app is built.
- Every task page needs an account: tests start with `account::sign_up`, which
  creates a new account with a unique address (so tests never share data, even
  on a reused database), and `page::create_todo_task` when they need a task.
- Write tests as `#[tokio::test(flavor = "multi_thread")]`: thirtyfour closes
  the browser session when the driver is dropped, which blocks on the default
  single-threaded test runtime.

Tests live in `e2e/tests/`; the harness lives in `e2e/src/` (`config`,
`process`, `readiness`, `backend_server`, `dev_server`, `browser`, `page`,
`account`, `app`).

| Variable | Default | Purpose |
| --- | --- | --- |
| `TORON_E2E_DATABASE_URL` | `DATABASE_URL` | PostgreSQL database of the backend the tests start (required unless `TORON_E2E_FRONTEND_URL` is set) |
| `TORON_E2E_FRONTEND_URL` | unset | Test an already running frontend, with its own backend, instead of starting the backend and `dx serve` |
| `TORON_E2E_FRONTEND_PORT` | `8090` | Port of the `dx serve` started by the tests |
| `CHROMEDRIVER` | `chromedriver` | Path of the chromedriver binary |
| `TORON_E2E_CHROMEDRIVER_PORT` | `9515` | Port chromedriver listens on |
| `TORON_E2E_HEADLESS` | `true` | Set to `false` to watch the browser |
| `TORON_E2E_STARTUP_TIMEOUT_SECS` | `600` | How long to wait for the first build |

The sync tests (`e2e/tests/sync.rs`, and the two-device test of `triage.rs`,
`carry_over.rs`, `daily_ritual.rs`, `reminders.rs`, `search.rs` and `to_deepen.rs`) need the whole Compose stack, since they
check that two browser sessions signed in as the same user see each other's
changes and that changes made offline (Chrome network emulation) are uploaded when
the connection returns. They are `#[ignore]`d in a plain `cargo test`; start the
stack (`docker compose up -d --build --wait`, which publishes the backend on port
`3000`, so stop any other backend first) and run:

```bash
TORON_E2E_FRONTEND_URL=http://localhost:8000 cargo test -- --ignored
```

The `Compose stack` job of the Backend CI workflow runs them. `TestApp::second_session`
opens the second device, and `network::set_offline` cuts or restores the network.

Invalid values stop the run with an error naming the variable. In CI, the
`End-to-end tests` job of Frontend CI uses the Chrome and chromedriver
preinstalled on the GitHub runner and a PostgreSQL service container, builds
the backend first, and the Docker image job waits for it.

## Run the Docker development environment

From the repository root, copy the environment template if needed:

```bash
cp .env.example .env
```

Start the development stack with Compose Watch:

```bash
docker compose -f docker-compose.yml -f docker-compose.dev.yml up --watch
```

The frontend development container runs Dioxus on container port `8080`,
published on host port `8081` (`FRONTEND_DEV_PORT`, so it does not collide
with PowerSync on `8080`), and synchronizes
changes to `toron_frontend/src`, `Dioxus.toml` and its Cargo manifests. The
other services are started alongside it so backend and sync integration can be
tested through the reverse proxy.

## Build and run the production frontend

Build the frontend image from the repository root:

```bash
docker compose build frontend
```

Start the production stack:

```bash
docker compose up -d
```

The image build fails if `dx build --release` fails, so a broken bundle is
never shipped. Published images are described in the
[DevOps guide](DEVOPS.md#container-images).

The Nginx-served frontend is available at `http://localhost:8000`. Nginx also
proxies `/api/` to the backend and `/powersync/` to the PowerSync service.

The Compose files expect `powersync/` and database initialization
configuration referenced by `docker-compose.yml`. Those files must be present
before starting the complete stack; standalone `dx serve` and the frontend
Cargo checks do not depend on them.

## Task service

The frontend task feature follows a local-first architecture organized by
logical level:

```text
      Home / Dioxus components
                 |
            TaskService
                 |
        TaskRepository trait
           /          \
Mock repository   PowerSync repository (future)
```

### Domain

`toron_frontend/src/models/` contains the `Task` entity, the `NewTask` command
and the `SyncStatus` state. Task fields are typed values, parsed once at the
boundary and never trusted as raw strings afterwards (rules in
[DATA_MODEL.md](DATA_MODEL.md)):

| Type | Rule |
| --- | --- |
| `TaskId` | Non-empty identifier |
| `TaskTitle` | Trimmed, 1 to 200 characters (`parse` returns `TaskTitleError`) |
| `TaskDescription` | Trimmed, 0 to 5000 characters |
| `TaskStatus` | `Backlog`, `Todo`, `Doing`, `Done` |
| `TaskPriority` | `P1` (most important) to `P5`, default `P3` |
| `TaskSchedule` | `Whenever`, `Deadline`, `At` or `Window`, over `LocalDate` and `LocalDateTime` (no time zone) |
| `Timestamp` | UTC milliseconds since the Unix epoch |

A task also carries `deleted_at` (soft delete, so a PowerSync-backed
implementation can synchronize deletions) and its `SyncStatus`.

### Service and repository boundary

`toron_frontend/src/services/task_service.rs` contains task use cases and does
not depend on Dioxus, HTTP or a database SDK. Identifiers and times come from
two injected ports, `IdGenerator` and `Clock` (`SequentialIdGenerator` and
`SystemClock` today, deterministic doubles in tests). Deleting a task only sets
`deleted_at`; `list` hides deleted tasks. `TaskRepository` is defined in
`toron_frontend/src/repositories/task_repository.rs`; it is the persistence
port implemented by `PowerSyncTaskRepository` (see
[Local database and synchronization](#local-database-and-synchronization)).

### Accounts and sessions

The app needs an account: `/inscription` creates one, `/connexion` signs in,
and the `Se déconnecter` button of the top bar signs out. Every other page sits
in the `RequireSession` layout, which sends signed-out visitors to
`/connexion`; `RequireSignedOut` sends signed-in users away from the two
account pages.

- Models: `EmailAddress` (trimmed, lowercased, `local@domain.tld`),
  `Password` (12 to 128 characters for a new account, redacted `Debug`),
  `UserId` (a UUID), `AccessToken` (redacted `Debug`) and `Session`
  (`user_id` and `email`). The form checks the same rules as the backend before
  sending anything.
- `services::AuthClient` calls `POST /api/auth/register` then
  `POST /api/auth/login` (sign-up) or only the latter (sign-in),
  `POST /api/auth/refresh` and `POST /api/auth/logout`, on the page's own
  origin, and turns failures into a typed `AuthError`. Messages are French
  and never say whether an address has an account: a sign-up with a taken
  address reads `Impossible de créer ce compte. Si tu as déjà un compte,
  connecte-toi.`
- `state::SessionStore` (Dioxus context) holds who is signed in.

Token storage trade-off (web target):

| What | Where | Why |
| --- | --- | --- |
| Access token (15 min) | memory only (`Signal`) | Nothing a script can read from storage; lost on reload, then fetched again with the refresh cookie |
| Refresh token (30 days, rotated) | `HttpOnly` cookie set by the backend, path `/api/auth` | Page scripts cannot read it at all; see [BACKEND.md](BACKEND.md#refresh-tokens) |
| Session marker (`user_id`, email) | `localStorage` (`toron.session.v1`) | Not a secret; keeps the user signed in across reloads and offline, so local tasks stay reachable |

A token in `localStorage` would survive reloads but could be read by any
script running on the page (XSS); an `HttpOnly` cookie cannot be read by
scripts at all. So the long-lived credential is an `HttpOnly` cookie, and the
access token stays in memory. The marker alone grants nothing on the backend:
API calls need the token.

At startup, `SessionStore::restore` calls `/api/auth/refresh` when a session
is stored (`services::restore_action` decides): a token for the same user is
kept; a `401` (expired, revoked or reused) signs out on this device; any other
failure (offline, server down) keeps the user signed in with their local data,
so going offline and back never signs anyone out unexpectedly. Phase 4 will
refresh again before syncing. Signing out calls `/api/auth/logout` (best
effort: offline, the cookie stays until it expires or the next sign-in
replaces it) and removes the marker and the token; the user's local tasks
stay on the device, scoped to their id, for their next sign-in. Covered by `e2e/tests/auth.rs`
(sign up, empty list, sign out, sign in again; guard; wrong password; short
password; a second user on the same browser does not see the first one's
tasks; a reload stays signed in with a working refresh cookie; sign-out
revokes it; a session ended by the server signs out at the next start).

### Local database and synchronization

Since Phase 4 the signed-in user's data lives in a local SQLite database kept in
sync by PowerSync ([ADR 0002](adr/0002-powersync-client.md)); the services and
views did not change, only the repositories behind the ports.

```text
views ─ TaskStore (state/) ─ services ─ repository traits ─ PowerSync repositories
                │                                              │ snapshot + write queue
                └─ UserSync (state/user_sync.rs) ── WebDatabase ── JS bridge ── PowerSync web SDK
```

- `powersync_bridge/` is a small JavaScript package (PowerSync web SDK 2.7.1,
  bundled with esbuild into `assets/powersync/`) exposing a `ToronDatabase` with
  string-only methods, called from Rust through `wasm-bindgen`. `npm run build`
  produces `bridge.js` and the SDK worker. The Docker images and the CI jobs
  build it before `dx build`. Tabs share one SQLite worker when the browser lets
  it start; if that fails (some embedded browsers refuse a shared worker's network
  requests), `openDatabase` retries with one dedicated worker per tab.
- `sync/` is the typed side. `LocalDatabase` is the port to the database
  (`execute_batch`, `query_json`); `sync/web/` (WASM only) implements it with the
  bridge, and tests implement it with an in-memory SQLite (`rusqlite`) that has the
  same `ps_crud` triggers. `SqlStatement` carries a constant SQL text and typed
  `SqlValue` parameters, never concatenated input. `LOCAL_SCHEMA` mirrors
  `DATA_MODEL.md` (timestamps as RFC 3339 text) plus a local-only
  `upload_failures` table.
- `PowerSyncTaskRepository` and `PowerSyncContributionRepository` implement the
  synchronous repository traits. Reads come from a `Snapshot` (the last rows read
  from SQLite). Writes update the snapshot at once and enqueue their SQL in an
  ordered `WriteQueue`, applied to the database in one transaction per change.
  A watch query refreshes the snapshot whenever the tables change, and is ignored
  while queued writes are not applied yet, so a view never flickers back to old
  data. Rows read from SQLite are validated again with the domain `parse` rules; an
  unreadable row is left out and reported (`Certaines données locales sont illisibles.`).
- `UserSync` (`state/user_sync.rs`) runs next to the `TaskStore` of the signed-in
  user: it opens `toron-<user id>.db` (one database per user, so accounts on one
  browser never see each other's data), applies the write queue, starts the
  watches, and connects to the PowerSync service. Dropping it disconnects and
  closes the database (sign-out).
- The sync endpoint is `TORON_POWERSYNC_URL` when the app was built with it,
  otherwise `<page origin>/powersync` (Nginx forwards that path to the service).
  With `dx serve`, build with `TORON_POWERSYNC_URL=http://localhost:8080`.
- Until the first read of the database finishes, the task page shows
  "Chargement…" instead of "Tâche introuvable" (`TaskStore::is_loaded`).
- The in-memory `MockTaskRepository`, `MockContributionRepository` and
  `SequentialIdGenerator` remain for unit tests, and the `Stored*` repositories
  over `localStorage` (`storage/`, `ScopedStorage`) are kept only to import data
  saved by earlier versions (see below).

#### Uploading local changes

PowerSync records every local change in its `ps_crud` queue. The bridge hands each
transaction to `TransactionUploader` (`sync/upload_transaction.rs`), which turns it
into requests (`UploadRequest`) sent by `ChangeUploader` to the backend write API
(`PUT`/`PATCH`/`DELETE` on `/api/tasks/{id}`, `/api/contributions/{id}`,
`/api/daily-plans/{id}` and `/api/reminders/{id}`) with
the user's access token (`HttpWriteApi`). A soft-deleted row is sent as `DELETE`.

- `401`: the token is refreshed once through the refresh cookie
  (`SessionStore::refreshed_token`) and the request is repeated; the token is also
  refreshed before it expires (`valid_token`, one minute margin, read from the JWT
  `exp`). Tokens are never logged.
- Network failure, `5xx`, `408`, `429` or no token: the transaction stays queued and
  is retried with exponential backoff (1 s, doubling, up to 60 s: `Backoff`). So is a
  `404` on a `PUT`: the backend is older than the app and does not know that kind of
  record yet.
- Any other refusal (`400`, `403`, `404` on an update, `409`, `422`) can never
  succeed: the row is recorded in `upload_failures` (kind and attempts), the
  transaction is completed so the queue moves on, and the row shows "échec de
  synchronisation". A `DELETE` of a row the backend does not know is a success.

#### Importing data saved by earlier versions

Earlier versions kept tasks and entries in `localStorage`: before accounts under
`toron.tasks.v1` / `toron.contributions.v1`, then per user under
`toron.user.<user id>.toron.tasks.v1` and so on. On the home page,
`LegacyImportOffer` asks once per user whether to import what `find_legacy_data`
(`services/legacy_import.rs`) found: the user's own scoped data plus the unscoped
data, deleted records left out, every record validated again by the `Stored*`
repositories (unreadable data finds nothing to offer). "Importer" inserts the
records into the PowerSync database with their ids and dates
(`TaskStore::import_legacy`), so they upload like any local change; "Ignorer"
imports nothing. Either answer is remembered under `toron.user.<id>.toron.import.v1`,
so the offer is not repeated. The first user who imports the unscoped data also
marks it taken (`toron.import.claimed.v1`), so another account on the same browser is
not offered it. The old keys are never deleted. Covered by the unit tests of
`legacy_import.rs` and `e2e/tests/legacy_import.rs`.

#### Live updates and sync status

The task and activity lists, and the status below, come from watch queries on the
local tables, so a change downloaded from another device appears without a reload.
Each row also carries a `sync_status` computed in SQL: `pending` while its changes
are in `ps_crud`, `failed` when recorded in `upload_failures`, otherwise `synced`
(`sync_status_label` gives the French labels). `TaskStore::sync_state` exposes the
connection (`ConnectionStatus`: connected, connecting, offline) and the queue
(`QueueStatus`: pending and failed counts).

The interface shows them in two places:

- **Per item**: each task in the list and its detail page show its `sync_status`
  label ("en attente de synchronisation", "synchronisée", "échec de synchronisation").
- **Globally**: `SyncIndicator` (`#sync-indicator`, under the navbar, with
  `data-state` = `offline`, `connecting`, `syncing` or `up-to-date`) reads
  `SyncState::summary()`: "Hors ligne", "Connexion…", "Synchronisation en cours" or
  "À jour", followed by "— N modification(s) en attente" or, when the server refused
  some, "— N modification(s) refusée(s)". The bridge follows the browser's `online` /
  `offline` events: it disconnects at once when the device loses its network (so the
  indicator reads "Hors ligne" without waiting for a request to fail) and connects
  again when it is back; the SDK also retries by itself while the service is down.

Covered by unit tests (the labels and status summary, the contract tests in `repositories/contract_tests.rs` run the
same scenarios against the mock, `Stored*` and PowerSync repositories on SQLite;
upload mapping, retry and backoff tests in `sync/`) and by the existing end-to-end
tests, which now run on the PowerSync database, and by `e2e/tests/sync.rs` (see
[End-to-end tests](#end-to-end-tests)).

### Task details

Tasks in the home list are clickable. Selecting a task navigates to its own
page, `/tasks/:id` (`views/task_page.rs`), a full-page detail view showing its
title, status and synchronization status. Tasks can also be opened from the
keyboard (Tab to focus, Enter to open), and the browser back button returns to
the list. The `<` button returns to the list too. An unknown or deleted id shows
a "Tâche introuvable" page with a link back. The production Nginx falls back to
`index.html`, so these URLs also work when opened directly. Covered by
`e2e/tests/routing.rs`. French UI labels for task status
and synchronization status are shared by the list and the detail view through
`src/components/labels.rs`.

### Shared state

`toron_frontend/src/state/` holds the `TaskStore`, created once in the root
`App` component and read by every view through `use_task_store()`. It wraps the
`TaskService` in a Dioxus signal, so a view that reads `store.tasks()`
re-renders after any change, and the list and the detail view always agree.
The task page gets the id from the URL and looks the task up in the store. A failed action is kept in `store.last_error()` and shown as an
alert. Writes today: the list checkbox, which toggles a task between `Done` and
`Todo` (clicking it does not open the detail view), the status action of the
detail view, and quick capture; the other actions arrive with the next stories.

### Editing a task

The detail view shows the description (when there is one) and a `Modifier`
button that swaps the card for `TaskEditForm`, pre-filled with the title, the
description, the schedule and the priority. `Enregistrer` parses every value with the same
rules as creation and calls the store's `edit_task` with a `TaskEdit`, which
updates them in a single change; an invalid value keeps the form open with a French
message, and `Annuler` leaves the task untouched. Covered by
`e2e/tests/edit_task.rs`.

### Schedule of a task

A task with a schedule shows it in the list and in the detail view, relative to
today when it is close ("aujourd'hui à 14:00", "demain"). A task without a date
shows nothing in the list, to keep it calm.

`ScheduleEditor` edits it with a `Quand` list (`Sans date`, `Date limite`, `Date et
heure`, `Créneau`) and the native date inputs the choice needs. What
is typed stays in a `ScheduleDraft` until `Enregistrer` turns it into a
`TaskSchedule`, or explains in French what is missing or wrong.

Today comes from the device's clock (`services/local_calendar.rs`), and
`state/day_changes.rs` updates it when the day changes while the app is open.
Covered by `e2e/tests/schedule.rs` and `e2e/tests/sync.rs`.

### Priority of a task

Every task shows its priority (`TaskPriorityBadge`, `P1` to `P5`) in the list and
in the detail view. Only `P1` and `P2` are coloured, so that an ordinary task
does not ask for attention. The edit form changes it (`PrioritySelect`). Covered
by `e2e/tests/priority.rs` and `e2e/tests/sync.rs`.

### Calm home view

The home page opens on the plan of the day (`HomeView::Today`, see
[Today view](#today-view)). The buttons of `HomeViewBar` switch to a list of
tasks by status (`HomeView::List` with a `TaskFilter`): `À faire et en cours`
(`En cours` tasks first), `Backlog` or `Terminées`. The chosen view lives in the
`TaskStore`, so it is kept when going to a task page and back. A finished task
leaves the plan and the active list as soon as it is checked, and is found under
`Terminées`. An empty list shows a friendly message per filter, storage
failures are shown as readable French alerts, and the list is keyboard friendly:
Tab reaches the filters, tasks and the `+` button, Enter or Space opens a task,
and the up and down arrows move the focus between tasks. Covered by
`e2e/tests/home_filters.rs`.

### Today view

`DayPlan::of` (`models/day_plan.rs`) sorts the unfinished tasks for the current
day, and `TodayView` shows them:

| Part | Tasks | Order |
| --- | --- | --- |
| `Aujourd'hui` | `En cours`, or dated today or earlier | Due day (late tasks first), priority, time |
| `7 prochains jours` (hidden when empty) | Dated one of the seven days after today | Day, priority, time |
| `À approfondir` (hidden when empty) | [Marked to deepen](#to-deepen) and in none of the parts above | Priority, then the one marked for the longest time |
| `N tâches sans date` (hidden when none) | `À faire` without a date; a link to the `À faire et en cours` list | |

- A task is dated by its first day, so a time window that is running belongs to
  today. It is late (`En retard`) once its last day has passed.
- The most important task of the day, chosen in the
  [daily ritual](#planning-page), comes before all others.
- On the same day and with the same priority, a task with a time comes before
  one without.
- The week is the next seven days, not the calendar week, so that it is not
  empty on a Sunday.
- A `Backlog` task with a date appears too: capturing it with a date was already
  planning it.

`Faire aujourd'hui`, on a task of a list or in the detail view, assigns an
unfinished task to today in one action (`TaskService::assign_to_day`). The
schedule moves to today: a time stays the same, a window keeps its times and
length, and a deadline, or the absence of a date, becomes a deadline today. A
`Backlog` task becomes `À faire`. The previous date is replaced. Covered by
`e2e/tests/today_view.rs`.

### To deepen

`À approfondir` (`ToDeepenButton`), on the task page and on each capture of the
triage, marks a task or an idea to come back to, or removes the mark (see
[the rules](DATA_MODEL.md#marking-a-task-to-deepen)). Every list shows the mark as a
badge (`ToDeepenBadge`).

- The home page lists these tasks under `À approfondir`. One planned for today or
  the next seven days stays there instead, with its badge, so that no task is shown
  twice.
- The ritual proposes them in its `Choisir` step under `À approfondir ?`, apart from
  the other suggestions. They need no step and no answer: one press plans a task for the
  day, and going on leaves the rest marked for another evening.

Covered by `e2e/tests/to_deepen.rs`.

### Search

The field at the top of the home page searches the titles, descriptions and
activity entries of every task, as the user types. The results replace the view
below it until the field is emptied (`Effacer` or Escape) or a view is chosen.
Opening a task and coming back keeps them.

- Every word must be found, whole or in part, anywhere in the task. Case, accents
  and ligatures do not matter (`oeuf` finds `Œufs`), and no character is an
  operator.
- Tasks still to be done come first. Finished and abandoned ones follow under
  `Terminées et abandonnées`, since an old note is often what one looks for. Deleted
  tasks and entries are never found.
- In each part, the tasks whose title contains every word come first, then the
  latest changed. When a word is only in the description or the activity, the result
  shows an excerpt.
- At most 50 results are shown; the page then says how many others there are.

`models/task_search.rs` does the work on the tasks in memory, so it needs no
network; [ADR 0003](adr/0003-search.md) says why it does not use SQLite's full-text
index. Covered by `e2e/tests/search.rs`.

### Planning page

`/planification` (`views/planning/`, linked from the navigation bar) is the daily
ritual: it prepares a day in four short steps. Before 18:00 (`DayPart`) it plans
today, and from 18:00 it plans tomorrow. The day is chosen when the page opens
and does not change under the user.

| Step (`RitualStep`) | Shows | Decides |
| --- | --- | --- |
| `Trier` | New captures | A day, a priority, or to abandon |
| `Décider` (skipped when empty) | Unfinished tasks | To keep, postpone, finish or abandon |
| `Choisir` | What is planned, suggestions, and tasks [to deepen](#to-deepen) | What to add to the day |
| `L'essentiel` | What is planned | The most important task |

- **Nothing is lost by leaving.** Every decision is stored when it is made, and
  no step is: the page resumes at the first step with something to decide, on
  this device or another. Any step can also be opened from the list at the top.
- **Suggestions** (`DayAgenda`) are the tasks that can move: without a date, or
  with a later deadline. Deadlines within two days of the planned day come
  first, then the priority, the earliest deadline and the oldest task. Five are
  shown at first. Adding one plans it for the day, like `Faire aujourd'hui`.
  Periods of the day, projects and workload come with Phase 9.
- **The most important task** is proposed from the priorities. It comes first in
  the Today view, with a badge, until it is finished.
- **Skipped in the evening**, the ritual is offered the next morning: the Today
  view shows a `RitualBanner` as long as the day to plan is not planned and there
  are open tasks.

Covered by `e2e/tests/daily_ritual.rs`.

**Triage.** `TriageList` shows the captured tasks still to be sorted
(`new_captures`, see [the rule](DATA_MODEL.md#sorting-captures)), oldest first. Each
one has its editors in place: `Aujourd'hui`, `Demain` or `Autre…` for the day
(`DayChoice`), the priority, `À approfondir` and `Abandonner`. What a task still lacks
(`Task::missing_fields`) is highlighted; today that is only the day, since every
task has a priority. Every choice is saved at once, and a sorted task stays in
place until `Continuer`, so that nothing jumps under the pointer. That button marks
the tasks on screen as sorted, and no other. A task may be
left without a day.

`TriageList` only receives tasks and handlers (`TriageActions`): the weekly
ritual (story 9.6) can use it with other tasks. Later fields (project, estimate)
are a new `MissingField` and a new editor.

**Unfinished tasks.** `LeftoverList` shows the open tasks whose last day is before
the planned day (`leftovers`), earliest first. What is planned for today joins
them once its time is over, or from 18:00 when it has no time. Each takes one press: `Garder
pour demain` (the time is kept), `Reporter d'une semaine`, `C'est fait` or
`Abandonner`; `Tout garder` keeps them all. New captures are left out until they
are sorted. A task moved later this way, or any other, shows `Reporté depuis …`
in the lists and on its page (`CarriedOverBadge`), see
[the rule](DATA_MODEL.md#carrying-a-task-over). Covered by
`e2e/tests/carry_over.rs`.

**Undo.** These actions are one press without a confirmation, and the `UndoBar`
offers to go back. The store remembers the tasks as they were before the last
action, until the user goes to another step or leaves the page. An action made on
another page is not offered there: the task may have changed since.

**Abandoned tasks** leave every list and are found under the `Abandonnées`
filter, which appears once there is one. `Reprendre` on the task page brings the
task back as it was. Covered by `e2e/tests/triage.rs`.

### Reminders

A task is reminded at its time, and the evening reminds to plan the next day (see
[the rules](DATA_MODEL.md#reminder)). A click on a notification opens the task, or
the planning page. Covered by `e2e/tests/reminders.rs`.

**They only work while Toron is open in a tab**, even in the background, and the
interface says so: there is no push service. They also need HTTPS (or
`localhost`), and do not work in the browsers of Android, which only accept
notifications from a service worker, nor on an iPhone. `ReminderSettings`, under
the lists of the home page, asks for the permission only when the user presses
`Activer les rappels`, and otherwise says whether reminders are on, blocked or
unavailable. Nothing else depends on the permission.

- `models/reminder.rs` derives the reminders from the tasks; `ReminderService`
  keeps those due now that no device has shown.
- `state/reminder_watch.rs` checks every 5 seconds, from 15 seconds after the page
  opens, so that what other devices showed is downloaded first. A browser slows
  down the timers of a background tab: a reminder may then be a minute late.
- `notifications/` holds the browser APIs. Native builds have no notifications yet
  and compile without them.

**Showing a reminder once.** In one browser, the first tab to take a lock named after
the reminder (Web Locks API) shows it. Between devices, a shown reminder is a
synchronized row: a page on screen shows a reminder at once, and a page in the
background waits 15 to 45 seconds for that row first (`ReminderQueue`). Two
devices still both show it when both are on screen, or when one is offline.

### Activity log

Progress lives on the task: the task page ends with an `Activité` section
(`components/activity_log.rs`) listing the task's `Contribution` entries, oldest
first, each with its creation time (formatted in UTC as `DD/MM/YYYY HH:MM UTC`;
local time is a later improvement). A text area adds an entry: the text is
parsed into a `ContributionContent` (trimmed, 1 to 5000 characters), an empty or
too long text shows a French message, and the field is cleared after a
successful add. `ContributionService` and `MockContributionRepository` mirror
the task ones (injected `IdGenerator` and `Clock`, soft delete); deleting a task
also soft deletes its entries. Failures of either service end up in the store's
`StoreError`. Covered by `e2e/tests/activity_log.rs`.

### Deleting a task

The detail view has a `Supprimer` button that first asks `Supprimer cette
tâche ?` with `Confirmer` and `Annuler`. Confirming calls the store's
`delete_task`, a soft delete: the task keeps its data with `deleted_at` set (so
the deletion can be synchronized later) and the view returns to the list, where
it no longer appears. Covered by `e2e/tests/delete_task.rs`.

### Task status

Every task shows its status as a badge (`TaskStatusBadge`: `Backlog`, `À faire`,
`En cours`, `Terminée`) in the list and in the detail view. Done tasks are also
struck through and greyed in the list. The detail view has one action button
that moves the task to its next status (`TaskStatus::next_step`): `Planifier`
(`Backlog` → `Todo`), `Commencer` (`Todo` → `Doing`), `Terminer` (`Doing` →
`Done`) and `Rouvrir` (`Done` → `Todo`). The list checkbox marks a task done
directly. Covered by `e2e/tests/status_change.rs`.

### Quick capture

`components/quick_capture.rs` renders a floating "+" button (bottom right) on
the list view. It opens a form with a title and two optional fields, `Date` and
`Heure`: a date alone is a deadline, a time alone is today at that time, both
are that day at that time, and neither leaves the task without a date. Enter or
`Ajouter` parses the input into a `NewTask` and calls the store's `add_task`, which creates a `Backlog`
task and switches the home page to a view that shows it: the plan of the day
when it is dated within the next seven days, `Backlog` otherwise (the detail view's `Planifier` action then moves it to `À faire`); an
empty or too long title keeps the form open with a French message
(`task_title_error_label`); Escape closes the form.

### Validation

The domain values have unit tests for every validation rule (trimming, empty
and too-long titles and descriptions, empty ids); the task service tests cover
creation with a fake clock and id generator, status changes, renaming,
describing and soft deletion; `components/labels.rs` has unit tests for every
UI status label. They run with the frontend Cargo test suite. The shared store is
covered by the end-to-end tests (`e2e/tests/shared_state.rs`), and quick capture by `e2e/tests/quick_capture.rs`.
