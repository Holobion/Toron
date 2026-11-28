# Toron roadmap

This document describes what Toron is meant to become and how to get there
incrementally. Each phase delivers a working application; each user story is a
small, testable increment that keeps the project working.

It is based on the author's design notes (the "Organization app" idea note and
the "Thoron" notebook sketches) and on the current state of the repository.

## Vision

Toron (from the French *toronner*, to twist strands into a rope) is a
**local-first organization app** that helps users weave the main thread of
their life: capture ideas quickly, plan them at the right moment, focus on one
task at a time and keep a calm overview of what is coming.

**The heart of Toron is a fluid workflow and automation that makes good
practices the easy path.** The user never has to remember a method: at each
step, Toron proposes the next action, prefills what it can infer and asks only
for what it cannot guess. Good habits (planning, focusing, reviewing, writing
down where you stopped) happen because they are the shortest path, not because
of discipline.

### Goals

1. **Avoid procrastination** — spread the workload over the week, guide the user
   into focus, measure what works and adapt the workload to real productivity
   without burnout.
2. **Keep a clear overview** — see today, this week, next week and the coming
   months in one place, which lowers stress and improves time management.
3. **Stay focused on the current task** — the task in progress is always
   visible, with its timer, checklist and activity log.

### Product principles

- **Fluid workflow first.** Every screen ends with an obvious next step that
  leads into the following one (capture → triage → plan → focus → close →
  review). A feature that breaks the flow or adds a step without a clear payoff
  is redesigned before it ships.
- **Automation nudges, the user decides.** Toron proposes (placements, follow-up
  tasks, carry-overs, priorities, resume slots) and the user confirms in one
  action. Nothing important changes silently; every automation can be undone.
- **Ask at the right moment.** Missing details are requested when they matter
  and the user has context: incomplete captures are completed during the daily
  and weekly planning, the state of a task is recorded right when it is
  finished or stopped.
- **Fast capture.** Creating a task or an idea takes one tap: a primary "+"
  button reachable with the thumb, a title, done.
- **Calm main view.** The home screen never shows everything: the backlog and
  unassigned tasks are only visible in the planning screen, to avoid anxiety.
- **Progress lives on the task.** No daily journal: progress, notes and research
  are recorded as activity entries on the task they belong to.
- **Every task gets a moment.** A task is either due before a date, scheduled at
  a precise time, or explicitly "whenever possible". Tasks without timing are
  brought back at the end of the day to be planned.
- **The app leads the rituals.** It guides the daily planning, the evening and
  end-of-week reviews, and invites the user to deepen tasks marked "to deepen".
- **Intent-driven navigation.** The main actions answer the user's intents:
  *I have an idea* → create a task; *what should I do?* → show the next task;
  *I work on a project* → show that project's tasks; *I am done* → finish task.
- **Local-first and private.** Everything works offline, syncs across devices
  when online, and each user's data is isolated.
- **Multi-platform.** Web first, then Linux, Windows and iOS through Dioxus
  desktop and mobile builds.

### Core workflow

The loop below is the backbone of the product. Each step lists what the user
does and what Toron automates to make the good practice effortless.

| Step | User | Toron automates |
| --- | --- | --- |
| Capture | Types a title, anywhere, anytime | Parses `@project`, `#label`, dates and times; anything missing is left for triage instead of blocking the capture |
| Triage | Completes project, priority, estimate and "when" | Lists new and incomplete backlog items during the daily and weekly rituals, highlights missing fields, suggests values |
| Plan the week | Sets a time budget per project | Shows fixed events and deadlines, places project periods around them, warns when a budget is not placed or overbooked; no tasks are placed at this level |
| Plan the day | Picks tasks for tomorrow and the most important one | Brings back leftovers, suggests tasks from tomorrow's periods and deadlines, auto-places them on the timeline, warns about overload or out-of-period tasks |
| Focus | Starts a task | Runs the focus ritual, the timer and the persistent current-task bar; tints the Today view with the current project, files new captures in it, keeps its kanban one click away and mutes other projects |
| Close or stop | Says how it went | Opens an end-of-task check-in: objective reached or not, checklist status, note on the exact state, stop reason, resume slot, and a prefilled follow-up task linked to the original |
| Review | Reflects on the day or week | Gathers statistics, slipped tasks and notes, and feeds them into the next planning |

### Target architecture

```text
 Dioxus app (web, desktop, mobile)           Server side
┌──────────────────────────┐          ┌──────────────────────────┐
│ Views / components        │          │ Axum backend             │
│ Services (use cases)      │  upload  │  - auth (JWT + JWKS)     │
│ Repositories (ports)      │ ───────► │  - write API (CRUD)      │
│ Local store (PowerSync    │          │  - validation            │
│ SQLite / browser storage) │          └────────────┬─────────────┘
└────────────▲─────────────┘                        │ SQL
             │ sync stream                ┌─────────▼─────────┐
      ┌──────┴───────────┐  logical repl. │ PostgreSQL 16     │
      │ PowerSync service │ ◄──────────── │ (source of truth) │
      └──────────────────┘                └───────────────────┘
```

## Domain model

The same data structures are shared by the frontend, the backend and the
database (documented once, mirrored as typed Rust structs on both sides). Every
synchronized entity carries `id`, `owner_id`, `created_at`, `updated_at` and
`deleted_at` (soft delete, so deletions can be synchronized).

### Core (MVP)

| Entity | Fields |
| --- | --- |
| `User` | id, timestamps |
| `Task` | id, owner_id, title, description, status, timestamps |
| `Contribution` (activity entry) | id, task_id, owner_id, content, timestamps |

`TaskStatus` is an enum: `Backlog` (draft) → `Todo` → `Doing` → `Done`.

### Added by later phases

| Entity / field | Purpose | Phase |
| --- | --- | --- |
| `Task.schedule` | Typed enum: `Deadline(date)`, `At(datetime)`, `Window(start, end)`, `Whenever` | 5 |
| `Task.priority`, `Task.progress` | Manual priority; progress set by the user or computed from children | 5, 7 |
| `Reminder` | When to notify about a task | 5 |
| `Task.estimate` | Expected duration, used by planning and the end-of-task check-in | 5 |
| `FocusSession` | Start and end time of work on a task (timer, statistics), end kind (`Done` or `Stopped`), stop reason and estimated progress | 6 |
| `Task.objective` | Expected outcome ("definition of done"), compared with the result when the task is closed | 6 |
| `Task.follows_id` | Optional reference to the task this one follows up on; shown in both activity logs | 7 |
| `ProjectBudget` | Hours the user wants to give a project in a given week | 9 |
| `Workspace` | Per-project settings applied to the Today view during the project's blocks: colour, default project for captures, projects muted during its blocks | 9 |
| `ChecklistItem` | Ordered checklist inside a task | 7 |
| `Project` | Name, description, label, priority, optional start and due dates | 7 |
| `UserStory` | Parent of tasks inside a project: name, description, label, priority, progress | 8 |
| `Milestone` | Project version: name, date, objectives, associated stories and tasks | 8 |
| `Sprint` | Start, end and workload capacity | 8 |
| `ProductivityPeriod` | Recurring time block (work, rest, personal), optionally assigned to a project | 9 |

Hierarchy: **Project → Milestone / Sprint → User story → Task → Checklist**.
Progress rolls up: checking the last checklist item proposes to close the task;
closing a task updates its user story, then the sprint and milestone progress.

## Current state (November 2026)

| Area | State |
| --- | --- |
| Frontend | Dioxus 0.7 app; layered `models` → `services` → `repositories`; in-memory mock repository with seed data; task list with read-only checkboxes; task detail view (uncommitted). |
| Domain | `Task` (title, `completed` boolean, timestamps, `SyncStatus`), `NewTask`; `TaskService` supports list, create, rename, set completed, delete (unit tested, not yet wired to the UI). |
| Backend | Crate with Axum, SQLx, Tokio dependencies; `main.rs` is still a placeholder. |
| Database / sync | Docker Compose services declared; `init-db/` and `powersync/` configuration files do not exist yet, so the full stack cannot start. |
| Tooling | `cargo fmt`, `cargo test`, `cargo check` for the frontend; no CI pipeline; no end-to-end tests. |

Known issues to address early:

- The PowerSync service and the frontend dev server both default to port `8080`.
- The PowerSync image uses the `latest` tag instead of a pinned version.
- `TaskService::create` builds a task with an empty id and zero timestamps and
  relies on the repository to fill them; identifiers and clocks should become
  explicit, typed dependencies.
- `Task.completed` must become the `TaskStatus` enum of the domain model.

## Working principles

- **One user story at a time.** Each story states its goal and definition of
  done before any code is written.
- **Smallest working increment first**, refined in later iterations.
- **The project keeps working between steps**: formatting, linting, tests and
  builds pass at the end of every story.
- **Strong typing at every boundary**: newtypes for identifiers and validated
  values (for example `TaskId`, `TaskTitle`), enums for states, typed errors,
  and validated parsing of all external input (HTTP, storage, environment).
- **Tests at every step**: unit tests for domain and services, integration tests
  for the backend and database, end-to-end tests for user flows.
- **Manual check for UI changes**: each UI story ends with a short checklist
  validated by a human.
- **Vertical slices after Phase 4**: once synchronization works, each feature is
  delivered end to end (schema migration, sync rules, backend validation,
  frontend repository, service, UI) so the app never drifts between layers.
- Documentation of decisions and behavior lives in `doc/`, in English.

### Definition of done (every story)

1. Acceptance criteria met.
2. `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` pass for each
   touched crate.
3. Relevant end-to-end tests pass (once the end-to-end harness exists).
4. Manual checklist validated for UI changes.
5. `doc/` updated (behavior, decisions, limitations).

---

## Phase 0 — Stabilize the foundation

**Goal:** a clean, reproducible baseline with automated checks, so every later
story can be validated the same way.

**Done when:** the working tree is committed, CI runs all checks on every push,
and a first end-to-end test opens the app and sees the task list.

| # | Story | How |
| --- | --- | --- |
| 0.1 | Finish and commit the task detail view | Run fmt, clippy and tests; manual checklist (open a task, see title, completion and sync status, go back); commit. |
| 0.2 | Resolve port conflicts and pin images | Move the frontend dev server or PowerSync to distinct ports in `.env.example` and Compose; pin `journeyapps/powersync-service` to an explicit version. |
| 0.3 | Continuous integration | GitHub Actions workflow: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` for `toron_frontend` and `toron_backend`; WASM build check (`dx build`). |
| 0.4 | End-to-end test harness | Add an `e2e/` project (Playwright with TypeScript in strict mode) that starts `dx serve`, opens the home page and asserts the task list is visible. Run it in CI. |

---

## Phase 1 — MVP: capture and track tasks locally (frontend only)

**Goal:** a single user can capture tasks in one tap, move them through their
statuses, record progress on them, and find everything again after a reload.
No backend yet — this is already "local-first".

**Done when:** a user can create, edit, change the status of and delete tasks,
add activity entries to a task, reload the page and find everything unchanged;
all flows are covered by end-to-end tests.

| # | Story | How |
| --- | --- | --- |
| 1.1 | Shared data model | Write `doc/DATA_MODEL.md` describing the core entities (`User`, `Task`, `Contribution`) as the single reference for frontend, backend and database. |
| 1.2 | Typed domain values | `TaskId`, `TaskTitle` (`parse` trims and rejects empty or overly long titles), `TaskDescription`, `TaskStatus` enum replacing `completed`, `deleted_at` for soft delete; inject an `IdGenerator` and a `Clock` into `TaskService`. Unit tests for every rule. |
| 1.3 | Shared task state in the UI | Hold the services in a Dioxus context so every view reads and writes the same state; views re-render after each change. |
| 1.4 | Quick capture | Primary floating "+" button (bottom right, thumb reachable) opening a minimal title input; submit on Enter; validation message for an empty title. E2E: add a task, see it in the list. |
| 1.5 | Change status | Status badge on cards and in the detail view; checkbox marks `Done`; actions to move `Todo` → `Doing` → `Done`. Done tasks are visually distinct. E2E: change status and assert it. |
| 1.6 | Edit a task | Edit title and description from the detail view, with the same validation as creation. E2E: edit and see the change in the list. |
| 1.7 | Delete a task | Delete with a confirmation step; soft delete (`deleted_at`) so it can later be synchronized. E2E: delete and assert the task disappears. |
| 1.8 | Detail view as a route | Replace the `selected_task` signal with a `/tasks/:id` route so the detail page has its own URL and the browser back button works; "task not found" page for unknown ids. |
| 1.9 | Activity log on a task | `Contribution` entity, repository and service; the detail view shows the log and lets the user add an entry ("progress lives on the task"). E2E: add an entry, see it with its timestamp. |
| 1.10 | Persist locally | `BrowserStorage` repositories (localStorage or IndexedDB) implementing the repository traits; serialize with Serde and validate data on read (corrupted entries are reported, not trusted). Keep the mocks for tests. E2E: create a task and an entry, reload, both still there. |
| 1.11 | Calm home view | Home shows `Todo` and `Doing` tasks only, `Doing` first; `Backlog` and `Done` are reachable through filters. Friendly empty state, readable storage errors, keyboard navigation. |

**Phase 1 manual checklist (example):** open `http://localhost:8080`, add three
tasks with the "+" button, start one, finish one, edit one, add an activity
entry, delete one, reload the page — remaining tasks, statuses and entries are
unchanged.

---

## Phase 2 — Backend foundation

**Goal:** a running Axum backend connected to PostgreSQL, with the core schema
ready for synchronization. The frontend is not connected yet.

**Done when:** `docker compose up` starts all services healthy, the backend
answers a health check, and migrations create the core tables.

| # | Story | How |
| --- | --- | --- |
| 2.1 | Typed configuration and health endpoint | Parse environment variables into a `Config` struct at startup (fail fast on invalid values); `GET /api/health` returns status and version; structured logging with `tracing`. Unit test for config parsing, integration test for the endpoint. |
| 2.2 | Backend layering | Mirror the frontend structure: `domain` (validated types shared conceptually with the frontend), `services`, `repositories` (SQLx), `routes` (Axum handlers); typed error enum mapped to HTTP responses. |
| 2.3 | Database schema | SQLx migrations for `users`, `tasks` and `contributions` following `doc/DATA_MODEL.md` (uuid ids, `owner_id`, status enum, timestamps, `deleted_at`); migrations run at startup. Integration tests against a real PostgreSQL instance. |
| 2.4 | Database initialization for replication | Create `init-db/` with the PowerSync replication role and the `powersync` publication on the synchronized tables. |
| 2.5 | Write API | `PUT`, `PATCH`, `DELETE` endpoints for tasks and contributions with request validation (the endpoint PowerSync clients upload local changes to). Integration tests for success and validation failures. |

---

## Phase 3 — Authentication and user isolation

**Goal:** every record belongs to a user; only its owner can read or modify it.

**Done when:** a user can sign up, sign in and sign out from the frontend; API
calls and sync are rejected without a valid token; data of user A is never
visible to user B (covered by tests).

| # | Story | How |
| --- | --- | --- |
| 3.1 | Signing keys and JWKS | Generate or load an RS256/EdDSA key pair from configuration; expose `GET /.well-known/jwks.json` (consumed by PowerSync via `JWKS_URI`). |
| 3.2 | Accounts | `POST /api/auth/register` and `POST /api/auth/login` with Argon2 password hashing, email validation and rate limiting; returns a short-lived access token. |
| 3.3 | Protected API | Axum extractor that verifies the token and yields a typed `AuthenticatedUser`; write endpoints only touch rows whose `owner_id` matches. Tests for missing, expired and foreign tokens. |
| 3.4 | Frontend sign-in | Sign-up / sign-in / sign-out screens; token stored securely; routes guarded until signed in. E2E: sign up, sign in, see an empty list, sign out. |
| 3.5 | Token refresh | Refresh token flow so offline-then-online users are not logged out unexpectedly. |

---

## Phase 4 — Local-first synchronization with PowerSync

**Goal:** data created offline on one device appears on another device once
both are online, without losing changes.

**Done when:** two clients signed in as the same user see each other's changes;
offline changes are uploaded when connectivity returns; the sync status shown
to the user reflects reality.

| # | Story | How |
| --- | --- | --- |
| 4.1 | Spike: PowerSync client in Dioxus | Time-boxed investigation: the PowerSync Rust SDK (check WASM/browser support and fit for future desktop and mobile builds), or the PowerSync web SDK through `wasm-bindgen` interop as a fallback. Record the decision as an architecture decision record in `doc/`. |
| 4.2 | PowerSync service configuration | `powersync/powersync.yaml` and `powersync/sync_rules.yaml` (one bucket per user, filtered by `owner_id = token_parameters.user_id`). Verify the service starts and replicates. |
| 4.3 | PowerSync repository adapters | PowerSync implementations of the repository traits with local SQL mutations; services and views stay unchanged. Contract tests shared with the mock and browser storage repositories. |
| 4.4 | Upload queue | Connector that sends queued local changes to the backend write API with the user token; failed uploads are marked and retried with backoff. |
| 4.5 | Live updates | PowerSync watch queries so views update when another device changes data. |
| 4.6 | Migrate local data | On first sign-in, offer to import data stored by the Phase 1 browser storage repositories. |
| 4.7 | Sync status UI | Global online/offline indicator and per-item sync badge. E2E with two browser contexts and simulated offline mode. |

---

## Phase 5 — Plan the day: dates, priorities and reminders

From here on, every story is a vertical slice (migration, sync rules, backend
validation, frontend repository, service, UI, tests).

**Goal:** every task has a moment, the user knows what to do today, and nothing
is forgotten.

**Done when:** the "Today" view shows the right tasks in the right order,
unfinished tasks carry over, and reminders fire at the right time.

| # | Story | How |
| --- | --- | --- |
| 5.1 | Task schedule | `TaskSchedule` enum: `Deadline(date)`, `At(datetime)`, `Window(start, end)` (covers events), `Whenever`. Quick capture accepts an optional time (today) or date. |
| 5.2 | Priority | Manual priority enum (P1–P5) on tasks, shown on cards. |
| 5.3 | Today view | Pool of today's tasks plus the week's tasks sorted by due date, then priority. Assign a task to today in one action. |
| 5.4 | Carry over | Unfinished tasks of previous days are proposed for the next day in the daily planning ritual (one action to keep, postpone or abandon) and flagged as carried over. |
| 5.5 | Reminders | `Reminder` entity; browser notifications (Notification API) at the scheduled time; tasks without timing trigger an end-of-day reminder to plan them. |
| 5.6 | Daily planning ritual | Guided flow during the evening review (or the next morning if skipped): 1. triage new captures (5.9), 2. decide on today's leftovers (tomorrow or later), 3. pick suggested tasks from tomorrow's periods and deadlines, 4. choose the most important task; auto-placement on the day timeline with overload and out-of-period warnings. |
| 5.7 | Search | Full-text search over task titles, descriptions and activity entries, reachable from the home screen. |
| 5.8 | "To deepen" flag | Mark a task or idea as "to deepen"; it appears in a dedicated home section and is proposed during the evening review. |
| 5.9 | Backlog triage | Reusable triage component listing tasks captured since the last ritual: inline project, priority, estimate and "when" editors, missing fields highlighted, "abandon" action. Used by the daily (5.6) and weekly (9.6) rituals. |

---

## Phase 6 — Focus mode

**Goal:** help the user start working and stay on the current task.

**Done when:** starting a task runs a focus ritual and a timer, the current task
is always visible, and focus time is recorded.

| # | Story | How |
| --- | --- | --- |
| 6.1 | Start task | "Start" button moves the task to `Doing`, records a `FocusSession` start time and shows a running timer on the card. |
| 6.2 | "Actually doing" view | Dedicated view of the current task: title, timer, checklist, activity log; stopping ends the session. |
| 6.3 | Focus ritual | Configurable "working habit" checklist shown before starting (for example: water, headphones, timer) that leads into the task. |
| 6.4 | Persistent current-task bar | Compact bar with timer and task name visible on every screen (sidebar on desktop, bottom bar on mobile). |
| 6.5 | Floating window | On desktop builds, an always-on-top mini window with timer and task name (keyboard shortcut to show or hide). Depends on Phase 11. |
| 6.6 | End-of-task check-in | "Finish" and "Stop" open a dialog: session summary, task objective, "objective reached?" (yes, partly, no) or estimated progress and stop reason, checklist status, a note on the exact state (saved as an activity entry), and for a stop a proposed resume slot. Offers a follow-up task (7.8). |

---

## Phase 7 — Projects, checklists and progress

**Goal:** organize tasks into projects and see how far each one has come.

**Done when:** tasks belong to projects, checklists drive task completion, and
progress rolls up from checklist to task to project.

| # | Story | How |
| --- | --- | --- |
| 7.1 | Projects | `Project` entity (name, description, label, priority, optional start and due dates); assign tasks to a project; quick capture supports `@project` and `#label` shortcuts. |
| 7.2 | Labels | Labels shared by projects and tasks, with filters. |
| 7.3 | Checklists | Ordered `ChecklistItem`s in a task; checking the last item proposes to close the task. |
| 7.4 | Progress | Progress bar on tasks: set manually, or computed from checklist items and child tasks; handles tasks with several degrees of completion. |
| 7.5 | Project views | All tasks of a project, and a project overview with progress and statistics. |
| 7.6 | Task lifecycle detail | Detail view organized as a timeline: Plan (description) → Todo (start and end dates) → Doing (checklist and activity) → Done ("how" and "why" retrospective notes). |
| 7.7 | Dependencies | A task can be blocked by another task; blocked tasks are not proposed as "next task". |
| 7.8 | Follow-up tasks | From the end-of-task check-in, create a follow-up prefilled from the original (project, priority, story, milestone, unfinished checklist items); `follows_id` links them and both activity logs show the link. |

---

## Phase 8 — Agile planning: backlog, user stories, sprints and milestones

**Goal:** plan projects in iterations, while keeping the daily view calm.

**Done when:** a user can refine a backlog, plan a sprint with a workload limit,
follow it on a kanban board, and see milestone progress update automatically.

| # | Story | How |
| --- | --- | --- |
| 8.1 | Planning screen | Separate "Plan" tab: the backlog (drafts and unassigned tasks) is only visible there, never on the home screen. |
| 8.2 | User stories | `UserStory` entity (name, description, label, priority) grouping tasks inside a project; not shown in the working view; its progress follows its tasks. |
| 8.3 | Sprints | Define sprint duration and workload capacity; start a sprint by selecting user stories (automatic proposal by priority); created tasks get the sprint dates. |
| 8.4 | Kanban board | Sprint board with `Todo`, `Doing`, `Done` columns and drag and drop. |
| 8.5 | Milestones | `Milestone` (name, date, objectives, associated stories and tasks); progress updates when tasks and stories are done. |
| 8.6 | Sprint review | End-of-sprint summary: done, not done, carried over to the backlog. |

---

## Phase 9 — Time-aware planning

**Goal:** plan with real time available instead of a flat list.

**Done when:** the user defines productivity periods, assigns projects to
recurring time blocks, and the app proposes the right tasks for the current
block.

| # | Story | How |
| --- | --- | --- |
| 9.1 | Productivity and rest periods | Onboarding step to define recurring work, rest and personal periods in a weekly grid. |
| 9.2 | Project time blocks | Assign projects to recurring productivity periods; tasks can also be pinned to a specific time. |
| 9.3 | Work and personal modes | Different display during work hours and personal hours (projects shown depend on the current block). |
| 9.4 | Next task proposal | During a project block, the home screen proposes that project's tasks ordered by priority ("what should I do?"). |
| 9.5 | Workload balancing | Spread tasks over the week according to available hours per day instead of fixed slots; warn when a day is overloaded. |
| 9.6 | Weekly planning ritual | Sunday ritual at the time-budget level, without placing tasks: set hours per project (compared with last week), see fixed events and deadlines read-only, place or auto-place project periods around them, warn about unplaced or overbooked budgets, triage new backlog items (5.9), write the week's intention. |
| 9.7 | Context-aware Today view | There is no separate workspace: during a project block, the Today view itself adapts. The page is tinted with the project colour and shows a "block in progress" badge; quick capture defaults to the current project (removable, `@` to pick another); the project's mini kanban is on the page with a one-key shortcut to the full board; the project's tasks come first, other projects are collapsed and their notifications muted until the block ends. Stored as a per-project `Workspace` profile (colour, muted projects, kanban shortcut). |

---

## Phase 10 — Overview, reviews and insights

**Goal:** see what is coming and learn from past weeks.

**Done when:** the combined calendar view, guided reviews and statistics are
available and help adjust the workload.

| # | Story | How |
| --- | --- | --- |
| 10.1 | Combined calendar view | One view with today, the current and next week (day grid) and the following months (month row), with time remaining shown relative to now. |
| 10.2 | Evening review | Guided end-of-day review: progress entries, tasks to deepen, planning of tasks without timing. |
| 10.3 | Weekly review | Guided end-of-week review: week overview, slipped tasks, one thing to change; it leads directly into the weekly planning ritual (9.6). |
| 10.4 | Statistics | Focus time, completed tasks and most productive periods, from `FocusSession` data. |
| 10.5 | Adaptive workload | Suggest the daily workload from average and recent productivity, to avoid both procrastination and burnout. |
| 10.6 | Recurring tasks | Daily, weekly and monthly recurrence rules. |

---

## Phase 11 — Platforms and polish

| # | Story | How |
| --- | --- | --- |
| 11.1 | Installable web app | PWA manifest and service worker. |
| 11.2 | Desktop builds | Dioxus desktop builds for Linux and Windows sharing the same domain and services; native notifications. |
| 11.3 | Mobile build | Dioxus mobile build for iOS; native notifications; thumb-friendly layout. |
| 11.4 | Internationalization | French and English UI texts. |
| 11.5 | Theming and accessibility | Dark mode, WCAG contrast, screen reader labels. |

---

## Phase 12 — Production readiness

| # | Story | How |
| --- | --- | --- |
| 12.1 | Security hardening | HTTPS behind a reverse proxy, security headers in Nginx, CORS policy, secrets out of `.env` in production, dependency audit (`cargo audit`) in CI. |
| 12.2 | Observability | Structured logs, request tracing, basic metrics and health checks for every service. |
| 12.3 | Backups and recovery | Scheduled PostgreSQL backups and a documented restore procedure. |
| 12.4 | Release pipeline | Versioned Docker images and app bundles built in CI, changelog, deployment documentation. |
| 12.5 | Account management | Change password, delete account and data export (GDPR). |

Security hardening that a phase depends on (for example rate limiting in 3.2)
is done in that phase, not postponed to Phase 12.

---

## Testing strategy

| Level | Scope | Tooling |
| --- | --- | --- |
| Unit | Domain types, services, validation, progress roll-up, scheduling rules, repository contracts with in-memory implementations | `cargo test` |
| Integration | Backend routes, SQLx repositories, migrations against real PostgreSQL | `cargo test` + PostgreSQL container |
| End-to-end | User flows in a real browser, including offline and multi-device sync | Playwright (TypeScript, strict mode) in `e2e/` |
| Manual | Visual and UX validation of each UI story | Checklist provided at the end of the story |

## Open decisions

These choices should be confirmed before the phase that needs them:

1. **End-to-end tool** (Phase 0): Playwright is proposed; alternatives are
   WebDriver-based Rust tools.
2. **Local persistence before sync** (Phase 1): localStorage (simplest) or
   IndexedDB (larger capacity, asynchronous).
3. **Authentication model** (Phase 3): own accounts with email and password, or
   an external identity provider.
4. **PowerSync client integration** (Phase 4): decided by spike 4.1, taking the
   desktop and mobile targets into account.
5. **Tasks without a date** (Phase 5): the notes say both "a task must always
   have a date" and "to do whenever possible (no date)". Proposed resolution:
   `Whenever` is allowed, but such tasks are brought back daily to be planned.
6. **User stories vs parent tasks** (Phase 8): separate `UserStory` entity, or
   a task that has subtasks and is hidden from the working view.
7. **Priority display** (Phase 7): whether project tasks show their own priority
   or inherit the project's.
