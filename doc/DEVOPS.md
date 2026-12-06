# DevOps

How Toron is checked, built, packaged and released: the CI workflows, the
container images, the Docker Compose stacks and the pinned tool versions.

For running the app locally, see the [README](../README.md#getting-started); for
crate-specific checks, see [FRONTEND.md](FRONTEND.md) and [BACKEND.md](BACKEND.md).

## Overview

```mermaid
flowchart LR
    push[Push / pull request / tag] --> fe{toron_frontend, e2e or toron_backend changed?}
    push --> be{toron_backend changed?}
    fe -- yes --> fchecks[Format, lint and test]
    fe -- yes --> wasm[WASM build]
    fe -- yes --> e2e[End-to-end tests]
    fchecks & wasm & e2e --> fimg[Docker image: toron-frontend]
    be -- yes --> bchecks[Format, lint and test]
    bchecks --> bimg[Docker image: toron-backend]
    fimg & bimg --> ghcr[(ghcr.io/holobion)]
```

There is one workflow per deliverable. Each workflow checks its code, and only
then builds the matching production image. No deployment target exists yet:
the pipeline stops at the registry.

## CI workflows

| Workflow | File | Jobs |
| --- | --- | --- |
| Frontend CI | [`.github/workflows/frontend.yml`](../.github/workflows/frontend.yml) | `Format, lint and test`, `WASM build`, `End-to-end tests`, `Docker image` |
| Backend CI | [`.github/workflows/backend.yml`](../.github/workflows/backend.yml) | `Format, lint and test`, `Compose stack`, `Docker image` |

### Jobs

| Job | Runs in | Commands |
| --- | --- | --- |
| Format, lint and test | the crate directory | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (backend: `cargo test --locked -- --include-ignored` with a `postgres:16-alpine` service container, see [BACKEND.md](BACKEND.md#validate-backend-changes)) |
| WASM build | `toron_frontend/` | `dx build --platform web` |
| End-to-end tests | `e2e/` | fmt, clippy, a build of the backend, then `cargo test --locked` against a PostgreSQL service container (unit tests of the harness and browser tests, see [FRONTEND.md](FRONTEND.md#end-to-end-tests)) |
| Compose stack | repository root | generate a throwaway signing key, `docker compose up --build --wait postgres backend`, then check `/api/health`, `/.well-known/jwks.json`, the replication role and the `powersync` publication |
| Docker image | repository root | Build the crate's `Dockerfile`, push to GHCR (see [Container images](#container-images)) |

The `Docker image` job declares `needs:` on every other job of its workflow, so
an image is never built from code that fails a check. The end-to-end job uses
the Chrome and chromedriver preinstalled on the GitHub `ubuntu-latest` runner
(`$CHROMEWEBDRIVER`).

### Triggers

| Event | Frontend CI | Backend CI |
| --- | --- | --- |
| Push to any branch | if `toron_frontend/**`, `e2e/**`, `toron_backend/**` or `frontend.yml` changed | if `toron_backend/**`, `db/**`, `docker-compose.yml` or `backend.yml` changed |
| Pull request | same path filter | same path filter |
| Tag `vX.Y.Z` | always | always |
| Manual (Actions tab, "Run workflow") | always | always |

A change that only touches documentation, `docker-compose.dev.yml` or `.env.example` runs
no workflow. GitHub does not apply path filters to tag pushes, so a release tag
always runs both workflows.

A new push on the same branch cancels the run still in progress for that
workflow (`concurrency` with `cancel-in-progress`).

### Caching and reproducibility

- `Cargo.lock` is committed for every crate (`toron_frontend`, `toron_backend`,
  `e2e`), and CI runs clippy and tests with `--locked`. A lock file that no
  longer matches `Cargo.toml` fails the build instead of being updated
  silently.
- [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) caches the
  Cargo registry and `target/` per job.
- Docker builds use the GitHub Actions cache (`type=gha`), scoped per image.

### Permissions and secrets

Workflows default to `contents: read`. Only the `Docker image` jobs get
`packages: write`, and they log in to GHCR with the built-in `GITHUB_TOKEN`.
No repository secret is needed. Pull requests never log in and never push.

## Container images

| Image | Dockerfile | Content |
| --- | --- | --- |
| `ghcr.io/holobion/toron-frontend` | [`toron_frontend/Dockerfile`](../toron_frontend/Dockerfile) | Release WASM bundle served by Nginx (`nginx:alpine`), port `80` |
| `ghcr.io/holobion/toron-backend` | [`toron_backend/Dockerfile`](../toron_backend/Dockerfile) | Release binary on `debian:bookworm-slim`, non-root user, port `3000`, `HEALTHCHECK` through `toron_backend healthcheck` |

### Tags

| Event | Pushed tags |
| --- | --- |
| Push to `main` | `latest`, `sha-<short sha>` |
| Tag `vX.Y.Z` | `X.Y.Z`, `X.Y`, `sha-<short sha>` |
| Pull request | none (image built only, as a check) |
| Push to another branch | no image job |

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

### Building locally

```bash
docker build -t toron-frontend:local toron_frontend
```

```bash
docker build -t toron-backend:local toron_backend
```

The frontend build fails when `dx build --release` fails, so a broken bundle is
never packaged.

## Docker Compose

| File | Purpose |
| --- | --- |
| [`docker-compose.yml`](../docker-compose.yml) | Production-like stack: PostgreSQL, PowerSync, backend, frontend (Nginx) |
| [`docker-compose.dev.yml`](../docker-compose.dev.yml) | Override for development: dev Dockerfiles, `docker compose watch` sync and rebuild rules |

`postgres` and `backend` start healthy (the backend applies its migrations at
startup). The backend needs the token signing key as a Compose secret,
`secrets/jwt_private_key.pem` by default (`JWT_PRIVATE_KEY_PATH`); generate
it once, it is never committed (see [BACKEND.md](BACKEND.md#signing-key)):

```bash
mkdir -p secrets && openssl genpkey -algorithm ed25519 -out secrets/jwt_private_key.pem
```

```bash
docker compose up -d --build --wait postgres backend
```

The CI "Compose stack" job generates a throwaway key the same way, makes it
readable by the container user (`chmod 644`, since the runner is not uid
`1000`), and also checks that `/.well-known/jwks.json` answers.

The full stack does not start yet: PowerSync needs `powersync/powersync.yaml`
and `powersync/sync_rules.yaml`, planned for Phase 4 of the
[roadmap](ROADMAP.md). Until then, do not start `powersync` (nor `frontend`,
which depends on it): its configuration files are missing, and Docker would
create empty directories in their place in the working tree.
PostgreSQL mounts `db/`, which creates the PowerSync replication role on
the first start of the data volume (see
[BACKEND.md](BACKEND.md#replication)).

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
| Dioxus CLI (`dx`) | `0.7.10` | `DIOXUS_CLI_VERSION` in `frontend.yml`, `ARG DIOXUS_CLI_VERSION` in both frontend Dockerfiles |
| cargo-binstall | `1.29.0` | `cargo-bins/cargo-binstall` action in `frontend.yml`, `ARG CARGO_BINSTALL_VERSION` in both frontend Dockerfiles |
| `dioxus-primitives` | commit `9a758255` | `rev` in `toron_frontend/Cargo.toml` |
| PowerSync service | `1.29.1` | `journeyapps/powersync-service` in `docker-compose.yml` |
| PostgreSQL | `16` (Alpine) | `postgres:16-alpine` in `docker-compose.yml` |
| GitHub Actions | major versions (`checkout@v6`, `rust-cache@v2`, Docker actions `@v4`–`@v7`) | workflow files |

### Updating a version

- **Dioxus:** keep `dx` aligned with the `dioxus` version in
  `toron_frontend/Cargo.lock` (`dx` warns when they differ). Update the
  workflow variable and both Dockerfile `ARG`s together, and install the same
  version locally:

  ```bash
  cargo binstall dioxus-cli@0.7.10
  ```

- **PowerSync and PostgreSQL:** change the image tag in `docker-compose.yml`,
  then update this table and the README services table.
- **Rust dependencies:** run `cargo update` in the crate, run its checks, and
  commit the new `Cargo.lock`.

## Releasing

1. Make sure `main` is green in both workflows.
2. Tag the commit and push the tag:

   ```bash
   git tag v0.1.0
   ```

   ```bash
   git push origin v0.1.0
   ```

3. Both workflows run their checks, then push `0.1.0` and `0.1` image tags.

Use [semantic versioning](https://semver.org/); the roadmap targets `v0.1` as
the first local MVP.

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| A workflow did not run after a push | Path filters: the push changed no file the workflow watches. Start it from the Actions tab if needed. |
| `cargo ... --locked` fails in CI | `Cargo.lock` is out of date: run the command locally without `--locked` and commit the lock file. |
| `dx and dioxus versions are incompatible` warning | The installed `dx` differs from the `dioxus` crate in `Cargo.lock`; see [Updating a version](#updating-a-version). |
| `CHROMEWEBDRIVER is not set on this runner` | The end-to-end job ran on a runner without preinstalled chromedriver; use `ubuntu-latest` or set `CHROMEDRIVER`. |
| `PortInUse` in end-to-end tests | A process still holds `8090`, `9515` or `3000` (often a leftover `dx serve`, or the Compose backend); stop it or set `TORON_E2E_FRONTEND_PORT` / `TORON_E2E_CHROMEDRIVER_PORT`. Port `3000` is fixed: `dx serve` proxies `/api` to it. |
| `TORON_E2E_DATABASE_URL is required` | The end-to-end tests start the backend, which needs PostgreSQL; set `TORON_E2E_DATABASE_URL` (or `DATABASE_URL`). |
| Frontend container exits with `host not found in upstream` | It was started outside Compose; run it with the stack or add `--add-host backend:… --add-host powersync:…`. |
| Port `8080` already in use | PowerSync and a standalone `dx serve` both default to it; see [Ports](#ports). |
