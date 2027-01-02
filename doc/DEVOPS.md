# DevOps

How Toron is checked, built, packaged and released: the CI workflows, the
container images, the Docker Compose stacks and the pinned tool versions.

For running the app locally, see the [README](../README.md#getting-started); for
crate-specific checks, see [FRONTEND.md](FRONTEND.md) and [BACKEND.md](BACKEND.md).

## Overview

```mermaid
flowchart LR
    pr[Pull request] --> checks[Checks of what changed: title, code, chart, images]
    checks -- squash and merge --> main[main]
    main --> rpr[Release PR kept up to date by release-please]
    rpr -- a maintainer merges it --> tag[Tag vX.Y.Z and GitHub Release]
    tag --> img[Docker images built and published]
    img --> ghcr[(ghcr.io/holobion)]
    tag --> pkg[Linux packages built and attached to the GitHub Release]
```

The shared parts (pull request title, releases, image publishing) come from the
[Holobion project template](https://github.com/Holobion/project-template),
adapted to the two images of Toron. The pipeline stops at the registry: clusters
pull the images with the [Helm chart](../helm/README.md).

## CI workflows

| Workflow | File | Jobs |
| --- | --- | --- |
| Frontend CI | [`.github/workflows/frontend.yml`](../.github/workflows/frontend.yml) | `Format, lint and test`, `WASM build`, `End-to-end tests` |
| Desktop CI | [`.github/workflows/desktop.yml`](../.github/workflows/desktop.yml) | `Format, lint and test` (window tests included, under a virtual display) |
| Backend CI | [`.github/workflows/backend.yml`](../.github/workflows/backend.yml) | `Format, lint and test`, `Compose stack` |
| Helm CI | [`.github/workflows/helm.yml`](../.github/workflows/helm.yml) | `Lint and render the chart` |
| Docker | [`.github/workflows/docker.yml`](../.github/workflows/docker.yml) | `Build` and `Publish`, once per image |
| Packages | [`.github/workflows/packages.yml`](../.github/workflows/packages.yml) | `Build for Linux`, `Attach to the GitHub Release` |
| PR title | [`.github/workflows/pr-title.yml`](../.github/workflows/pr-title.yml) | `Validate PR title` |
| Release | [`.github/workflows/release.yml`](../.github/workflows/release.yml) | `Release PR`, `Docker images`, `Installable packages` |

### Jobs

| Job | Runs in | Commands |
| --- | --- | --- |
| Format, lint and test | the crate directory | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (backend: `cargo test --locked -- --include-ignored` with a `postgres:16-alpine` service container, see [BACKEND.md](BACKEND.md#validate-backend-changes)) |
| WASM build | `toron_frontend/` | Node.js 22, `npm ci`, `npm test` and `npm run build` in `powersync_bridge/` (the PowerSync bridge), then `dx build --platform web` |
| End-to-end tests | `e2e/` | the bridge build (as above), fmt, clippy, a build of the backend, then `cargo test --locked` against a PostgreSQL service container (unit tests of the harness and browser tests, see [FRONTEND.md](FRONTEND.md#end-to-end-tests)) |
| Compose stack | repository root | generate a throwaway signing key, `docker compose up --build --wait` (the whole stack), then check `/api/health`, `/.well-known/jwks.json`, the replication role and the `powersync` publication, and run [`scripts/check-sync.sh`](../scripts/check-sync.sh) directly and through Nginx (a task written through the API reaches its owner's sync stream, and nobody else's), then the sync end-to-end tests of `e2e/` (two browsers, offline mode) against the stack |
| Build (Docker) | each crate directory | Build the crate's `Dockerfile` into an archive, without any right to publish |
| Publish (Docker) | — | Push those exact archives to GHCR, once both images are built (see [Container images](#container-images)) |
| Build for Linux | `toron_desktop/` | `dx bundle --platform desktop --release` (`.deb` and AppImage), then install the `.deb` and check that the application stays open under a virtual display |
| Attach to the GitHub Release | — | Upload the packages and their `SHA256SUMS`, for a release only |
| Validate PR title | — | Check the title against the [commit convention](../CONTRIBUTING.md#commit-convention): it becomes the commit message release-please reads |

The images of a release are built from `main` without waiting for Frontend CI
and Backend CI: make sure both are green before merging the Release PR. The
end-to-end job uses
the Chrome and chromedriver preinstalled on the GitHub `ubuntu-latest` runner
(`$CHROMEWEBDRIVER`).

### Triggers

| Event | Frontend CI | Backend CI |
| --- | --- | --- |
| Push to `main` | if `toron_frontend/**`, `e2e/**`, `toron_backend/**` or `frontend.yml` changed | if `toron_backend/**`, `toron_frontend/**`, `e2e/**`, `db/**`, `powersync/**`, `scripts/check-sync.sh`, `docker-compose.yml` or `backend.yml` changed |
| Pull request to `main` | same path filter | same path filter |
| Release PR | skipped | skipped |
| Manual (Actions tab, "Run workflow") | always | always |

A change that only touches documentation, `docker-compose.dev.yml` or `.env.example` runs
no code check. Neither does a branch without a pull request: open one, as a draft
if needed, or start the workflow by hand.

Desktop CI runs when `toron_desktop/**` or `desktop.yml` changed. Helm CI runs when `helm/**`, `db/**`, `powersync/**` or `helm.yml` changed.
PR title runs on every pull request except the Release PR, and Release on every push to `main`. Docker
runs on pull requests that change `toron_frontend/**`, `toron_backend/**` or
`docker.yml` (build only), when Release calls it, and by hand. Packages follows the
same rules for `toron_desktop/**` and `packages.yml`; outside a release, the
packages are only kept as workflow artifacts, for 7 days.

Two rules keep the runs useful. Give them to every new workflow that runs on pull
requests:

- `concurrency`: a new push to a pull request cancels the run of the previous
  push. Runs on `main`, release builds and runs started by hand are never
  cancelled.
- `if: ${{ !startsWith(github.head_ref, 'release-please--') }}` on every job that
  does not depend on another one: skips the Release PR, which only changes
  version numbers and the changelog.

### Caching and reproducibility

- `Cargo.lock` is committed for every crate (`toron_frontend`, `toron_backend`,
  `toron_desktop`, `e2e`), and CI runs clippy and tests with `--locked`. A lock file that no
  longer matches `Cargo.toml` fails the build instead of being updated
  silently.
- [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) caches the
  Cargo registry and `target/` per job.
- Docker builds use the GitHub Actions cache (`type=gha`), scoped per image.

### Permissions and secrets

Workflows default to `contents: read`. Only the `Publish` jobs get
`packages: write`, and they log in to GHCR with the built-in `GITHUB_TOKEN`.
Release may also write contents, issues and pull requests, to maintain the
Release PR. So may `Attach to the GitHub Release`, the only job of
Packages with that right. No repository secret is needed. Pull requests never log in and never push.

## Container images

| Image | Dockerfile | Content |
| --- | --- | --- |
| `ghcr.io/holobion/toron-frontend` | [`toron_frontend/Dockerfile`](../toron_frontend/Dockerfile) | Release WASM bundle served by Nginx (`nginx:alpine`), port `80` |
| `ghcr.io/holobion/toron-backend` | [`toron_backend/Dockerfile`](../toron_backend/Dockerfile) | Release binary on `debian:bookworm-slim`, non-root user, port `3000`, `HEALTHCHECK` through `toron_backend healthcheck` |

### Tags

| Event | Pushed tags |
| --- | --- |
| Release `vX.Y.Z` | `X.Y.Z`, `latest`, `sha-<short sha>` |
| Docker started by hand | the last released version, `sha-<short sha>`, and `latest` from `main` |
| Pull request | none (image built only, as a check) |
| Push to a branch, `main` included | no image job |

Tags and OCI labels (source repository, revision, creation date) are computed
by `docker/metadata-action`; the source label links each package to the
repository on GitHub.

### Using the images

```bash
docker pull ghcr.io/holobion/toron-frontend:latest
```

- New packages are private by default. Change their visibility in the package
  settings on GitHub if they should be public; pulling a private package needs
  `docker login ghcr.io` with a token that has `read:packages`.
- The frontend image's Nginx proxies `/api/` to `backend:3000` (prefix kept) and
  `/powersync/` to `powersync:8080`. Nginx resolves those hosts at startup, so
  the image only starts inside the Compose network (or with matching
  `--add-host` entries).
- Hashed assets are cached for a year, but `/assets/powersync/` (the bridge and
  its worker) keeps its file names between releases, so Nginx tells browsers to
  revalidate it (`Cache-Control: no-cache`).

### Building locally

```bash
docker build -t toron-frontend:local toron_frontend
```

```bash
docker build -t toron-backend:local toron_backend
```

The frontend build fails when `dx build --release` fails, so a broken bundle is
never packaged.

## Installable packages

| File | For |
| --- | --- |
| `toron-X.Y.Z-linux-amd64.deb` | Debian 13, Ubuntu 24.04, Linux Mint 22 and later |
| `toron-X.Y.Z-linux-x86_64.AppImage` | Other x86-64 distributions with glibc 2.39 or later |
| `SHA256SUMS` | Checking a download: `sha256sum --check --ignore-missing SHA256SUMS` |

They contain [`toron_desktop`](DESKTOP.md), the window on the web frontend of the
user's server. Their name, identifier and icon are in
[`Dioxus.toml`](../toron_desktop/Dioxus.toml). Keep the identifier: systems use it
to recognise an update of the same application.

Android, Windows and iOS come next, in that order, each as one more build job
whose artifact is named `packages-<platform>`: the publish job collects them all.

## Docker Compose

| File | Purpose |
| --- | --- |
| [`docker-compose.yml`](../docker-compose.yml) | Production-like stack: PostgreSQL, PowerSync, backend, frontend (Nginx) |
| [`docker-compose.dev.yml`](../docker-compose.dev.yml) | Override for development: dev Dockerfiles, `docker compose watch` sync and rebuild rules, and the PowerSync URL the dev server is built with (`TORON_POWERSYNC_URL`, the service is on another port than the page) |

All four services start healthy: `postgres`, then `backend` (it applies its
migrations at startup), then `powersync` (it reads the backend's JWKS), then
`frontend`. The backend needs the token signing key as a Compose secret,
`secrets/jwt_private_key.pem` by default (`JWT_PRIVATE_KEY_PATH`); generate
it once, it is never committed (see [BACKEND.md](BACKEND.md#signing-key)):

```bash
mkdir -p secrets && openssl genpkey -algorithm ed25519 -out secrets/jwt_private_key.pem
```

```bash
docker compose up -d --build --wait
```

The CI "Compose stack" job generates a throwaway key the same way, makes it
readable by the container user (`chmod 644`, since the runner is not uid
`1000`), and also checks that `/.well-known/jwks.json` answers.

PostgreSQL mounts `db/`, which creates the PowerSync replication role and the
PowerSync storage database on the first start of the data volume (see
[BACKEND.md](BACKEND.md#replication) and [PowerSync](#powersync)).

### PowerSync

The `powersync` service (PowerSync Open Edition, `start -r unified`) reads two
files from [`powersync/`](../powersync/):

| File | Content |
| --- | --- |
| [`powersync.yaml`](../powersync/powersync.yaml) | Source database (`PS_DATA_SOURCE_URI`, through the replication role), bucket storage (`PS_STORAGE_SOURCE_URI`), port, and client authentication: the backend's JWKS (`PS_JWKS_URI`, from `JWKS_URI`) and the token audience (`PS_JWT_AUDIENCE`, from `JWT_AUDIENCE`). The service only substitutes variables whose name starts with `PS_`. `block_local_jwks: false` lets it read the JWKS from the backend container on the private network. |
| [`sync_rules.yaml`](../powersync/sync_rules.yaml) | Sync Streams (edition 3, subscribed automatically): `tasks` and `contributions` rows whose `owner_id` is the token's user (`auth.user_id()`, the `sub` claim), soft-deleted rows excluded. Edition 3 sends timestamps as ISO 8601 text. |

What reaches clients is bounded twice: the `powersync` publication lists only
`users`, `tasks` and `contributions` (never `credentials` nor
`refresh_tokens`), and the streams only select the user's own tasks and
contributions.

Bucket storage lives in its own database, `powersync_storage`
(`POWERSYNC_STORAGE_DB`), created by `db/02-powersync-storage.sh`. On a data
volume created before that script existed, run it once:

```bash
docker compose exec postgres /docker-entrypoint-initdb.d/02-powersync-storage.sh
```

Clients reach PowerSync through Nginx at `/powersync/` (the prefix is removed
before proxying); the published port `8080` is for development and the
end-to-end tests. The service answers CORS preflights for any origin.

A reverse proxy placed in front of Toron must forward WebSocket upgrades on
`/powersync/`: the [Linux application](DESKTOP.md) syncs over WebSocket, and
receives nothing without them. Other browsers use an HTTP stream. With Nginx:

```nginx
proxy_http_version 1.1;
proxy_set_header Upgrade $http_upgrade;
proxy_set_header Connection "upgrade";
```

Check that a running stack replicates user by user (needs `curl` and
`python3`; the second form goes through Nginx):

```bash
scripts/check-sync.sh
```

```bash
scripts/check-sync.sh http://localhost:3000 http://localhost:8000/powersync
```

### Ports

| Service | Host port | Variable |
| --- | --- | --- |
| `frontend` (Nginx) | `8000` | `FRONTEND_PORT` |
| `frontend` (dev server, dev override) | `8081` | `FRONTEND_DEV_PORT` |
| `backend` | `3000` (published on `127.0.0.1` only, so clients cannot bypass Nginx and spoof `X-Real-IP`) | `BACKEND_PORT` |
| `powersync` | `8080` | `POWERSYNC_PORT` |
| `postgres` | `5432` | `POSTGRES_PORT` |

Defaults live in [`.env.example`](../.env.example); copy it to `.env` to change
them. A standalone `dx serve` also uses `8080` by default, so stop PowerSync or
pass `--port` to `dx serve` when both run at the same time. The end-to-end
tests use `8090` and `9515`.

## Pinned versions

| Tool or image | Version | Where it is set |
| --- | --- | --- |
| Rust toolchain | latest stable | `dtolnay/rust-toolchain@stable` in workflows, `rust:1-slim-bookworm` in Dockerfiles |
| Dioxus CLI (`dx`) | `0.7.10` | `DIOXUS_CLI_VERSION` in `frontend.yml` and `packages.yml`, `ARG DIOXUS_CLI_VERSION` in both frontend Dockerfiles |
| cargo-binstall | `1.29.0` | `cargo-bins/cargo-binstall` action in `frontend.yml` and `packages.yml`, `ARG CARGO_BINSTALL_VERSION` in both frontend Dockerfiles |
| `dioxus-primitives` | commit `9a758255` | `rev` in `toron_frontend/Cargo.toml` |
| PowerSync web SDK | `2.7.1` | `@powersync/web` in `toron_frontend/powersync_bridge/package.json` (exact versions locked by `package-lock.json`) |
| Node.js | `22` | `actions/setup-node` in `frontend.yml`, `nodejs npm` from Debian in both frontend Dockerfiles |
| PowerSync service | `1.29.1` | `journeyapps/powersync-service` in `docker-compose.yml` and `helm/values.yaml` |
| PostgreSQL | `16` (Alpine) | `postgres:16-alpine` in `docker-compose.yml` and `helm/values.yaml` |
| Helm | `3.19.4` (the one of Argo CD 3.4) | `azure/setup-helm` in `helm.yml` |
| GitHub Actions | major versions (`checkout@v7`, `rust-cache@v2`, Docker actions `@v4`–`@v7`) | workflow files |

### Updating a version

- **Dioxus:** keep `dx` aligned with the `dioxus` version in
  `toron_frontend/Cargo.lock` (`dx` warns when they differ). Update the
  variable of both workflows and both Dockerfile `ARG`s together, and install the same
  version locally:

  ```bash
  cargo binstall dioxus-cli@0.7.10
  ```

- **PowerSync and PostgreSQL:** change the image tag in `docker-compose.yml`
  and `helm/values.yaml`, then update this table and the README services table.
- **Rust dependencies:** run `cargo update` in the crate, run its checks, and
  commit the new `Cargo.lock`.

## Releasing

[release-please](https://github.com/googleapis/release-please) computes the
version and writes the changelog from the commit messages. Nobody edits a
version or pushes a tag by hand; the rules are in
[CONTRIBUTING.md](../CONTRIBUTING.md#how-a-release-happens).

1. Each merge into `main` updates the **Release PR**.
2. Make sure `main` is green in every workflow. The checks skip the Release
   PR itself. GitHub may still show an **Approve workflows to run** button on it,
   because a bot opens it: you can merge without clicking it.
3. Merge the Release PR. The `Release` workflow creates the tag and the GitHub
   Release, then publishes both images.

| File | Role |
| --- | --- |
| `release-please-config.json` | How versions are computed, and the files that hold them: `helm/Chart.yaml` (`appVersion`), `Cargo.toml` and `Cargo.lock` of `toron_frontend` and `toron_backend` |
| `.release-please-manifest.json` | The last released version (`0.0.0` until the first release, which is `0.1.0`) |

The `e2e` crate is never published, so its version does not follow the releases.

### One-time repository setup

Allow the release workflow to open the Release PR:

```bash
gh api --method PUT repos/Holobion/Toron/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=true
```

Allow only squash merges, and use the pull request title as the commit message:

```bash
gh api --method PATCH repos/Holobion/Toron -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false -F delete_branch_on_merge=true -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY --silent
```

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| No Release PR appears | No `feat`, `fix`, `perf` or `revert` was merged since the last release, or a title does not follow the convention. Read the logs of the `Release` run. |
| The tag exists but there is no image | The `Docker images` job failed. Fix the cause, then start `docker.yml` by hand from `main`. |
| The Release PR proposes the wrong version | Add a `Release-As: x.y.z` footer to a commit message. |
| The checks of the Release PR are skipped | This is expected, see [Triggers](#triggers). |
| `PR title` fails | Rename the pull request. The check runs again by itself. |
| A workflow did not run after a push | Path filters: the push changed no file the workflow watches. Start it from the Actions tab if needed. |
| `cargo ... --locked` fails in CI | `Cargo.lock` is out of date: run the command locally without `--locked` and commit the lock file. |
| `dx and dioxus versions are incompatible` warning | The installed `dx` differs from the `dioxus` crate in `Cargo.lock`; see [Updating a version](#updating-a-version). |
| `CHROMEWEBDRIVER is not set on this runner` | The end-to-end job ran on a runner without preinstalled chromedriver; use `ubuntu-latest` or set `CHROMEDRIVER`. |
| `PortInUse` in end-to-end tests | A process still holds `8090`, `9515` or `3000` (often a leftover `dx serve`, or the Compose backend); stop it or set `TORON_E2E_FRONTEND_PORT` / `TORON_E2E_CHROMEDRIVER_PORT`. Port `3000` is fixed: `dx serve` proxies `/api` to it. |
| `TORON_E2E_DATABASE_URL is required` | The end-to-end tests start the backend, which needs PostgreSQL; set `TORON_E2E_DATABASE_URL` (or `DATABASE_URL`). |
| Frontend container exits with `host not found in upstream` | It was started outside Compose; run it with the stack or add `--add-host backend:… --add-host powersync:…`. |
| Port `8080` already in use | PowerSync and a standalone `dx serve` both default to it; see [Ports](#ports). |
| PowerSync exits with `Variables must start with "PS_"` | A `!env` value in `powersync/powersync.yaml` names a variable without the `PS_` prefix; pass it under a `PS_` name in `docker-compose.yml`. |
| PowerSync logs `database "powersync_storage" does not exist` | The data volume predates `db/02-powersync-storage.sh`; run it once (see [PowerSync](#powersync)). |
