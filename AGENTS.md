# Instructions for AI assistants

## Commits, pull requests and releases

The commit convention is defined in [`CONTRIBUTING.md`](CONTRIBUTING.md#commit-convention), which is the single source of truth. Read it before writing any commit message and follow it exactly.

Releases are generated from commit messages by release-please, so a wrong message produces a wrong version or changelog:

- Use Conventional Commits: `<type>(<optional scope>): <description>`, with the types listed in `CONTRIBUTING.md`.
- Write in English, in the imperative mood, in lowercase, without a trailing period, and keep the first line under 72 characters.
- Mark a breaking change with `!` after the type or scope and a `BREAKING CHANGE:` footer.
- Make one logical change per commit. Pull request titles follow the same format, because pull requests are squash-merged.
- Never edit the version of `toron_frontend`, `toron_backend` or `toron_desktop` (`Cargo.toml`, `Cargo.lock`), the `appVersion` in `helm/Chart.yaml`, `.release-please-manifest.json` or `CHANGELOG.md`. The Release PR does it.
- Raise the chart `version` in `helm/Chart.yaml` by hand only when the chart itself changes.

## Deployment contract

The Docker images, the Compose file and the Helm chart rely on the same rules. Keep them true when you change the application:

- The frontend image serves plain HTTP on port `80`, and `GET /` answers with a success status. Its Nginx forwards `/api/` to `backend:3000` and `/powersync/` to `powersync:8080`.
- The backend image serves plain HTTP on port `3000`, and `GET /api/health` answers with a success status when the database is reachable.
- The configuration comes from environment variables. The backend reads its database from `DATABASE_URL`; see [`doc/BACKEND.md`](doc/BACKEND.md).
- `docker-compose.yml` and the chart share the files of `db/` and `powersync/`.
- Secrets never appear in Git, in a values file or in an image.

## Project guides

- The documentation index is [`doc/README.md`](doc/README.md). Update the matching document in the same change.
- Before changing the frontend, read [`toron_frontend/AGENTS.md`](toron_frontend/AGENTS.md): it describes the Dioxus 0.7 API.
