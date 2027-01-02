# Toron documentation

Start from what you need:

| I want to… | Read |
| --- | --- |
| Understand what Toron is, why it exists and its philosophy | [About Toron](ABOUT.md) |
| See what is built today, its known issues, and run it | [Project README](../README.md) |
| Know what comes next and how it will be built | [Roadmap](ROADMAP.md) |
| Know the entities, fields and validation rules | [Data model](DATA_MODEL.md) |
| Work on the Dioxus app (run, components, checks, task service, end-to-end tests) | [Frontend](FRONTEND.md) |
| Work on the Linux application (server address, window, packages) | [Desktop](DESKTOP.md) |
| Work on the Axum backend (state, role, endpoints, configuration) | [Backend](BACKEND.md) |
| Run the whole stack with Docker | [Project README · Getting started](../README.md#getting-started) |
| Understand CI, container images, Compose, pinned versions and releases | [DevOps](DEVOPS.md) |
| Contribute: workflow, commit convention and release process | [Contributing](../CONTRIBUTING.md) |
| Deploy on Kubernetes | [Helm chart](../helm/README.md) |
| Know why an architecture choice was made | [Architecture decision records](adr/) ([0001: authentication](adr/0001-authentication.md), [0002: PowerSync client](adr/0002-powersync-client.md), [0003: desktop application](adr/0003-desktop-application.md)) |

## Conventions

- Documentation is written in English, in `doc/`.
- Each document has one purpose: product (`ABOUT.md`), plan (`ROADMAP.md`),
  current state and setup (`README.md`), technical guides (`FRONTEND.md`,
  `DESKTOP.md`, `BACKEND.md`, `DEVOPS.md`), the shared data model (`DATA_MODEL.md`) and
  architecture decision records (`adr/NNNN-title.md`).
- When a story changes behavior, setup or a decision, the matching document is
  updated in the same change.
