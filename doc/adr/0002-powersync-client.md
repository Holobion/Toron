# ADR 0002: PowerSync web SDK through a JavaScript bridge

- **Status:** accepted (Phase 4, spike 4.1)
- **Date:** 2026-12-06
- **Roadmap:** open decision 4, "PowerSync client integration"

## Context

Toron's frontend is a Dioxus 0.7 app compiled to WebAssembly
(`wasm32-unknown-unknown`) for the browser, with desktop and mobile builds
planned (Phase 11). Phase 4 replaces the `localStorage` repositories with a
local SQLite database that PowerSync keeps in sync with PostgreSQL.

Two client options were in the roadmap:

1. the **PowerSync Rust SDK** (crate `powersync`), used directly from Rust;
2. the **PowerSync web SDK** (`@powersync/web`), called from Rust through
   `wasm-bindgen`.

Evidence gathered during the spike (December 2026):

| Question | Finding |
| --- | --- |
| Rust SDK status | `powersync` 0.2.0, beta. The supported-platforms page says it supports "all `std` Rust targets" but is "only tested on Linux"; browsers and WASM are not mentioned. |
| Rust SDK in the browser | `cargo build --target wasm32-unknown-unknown` of `powersync` 0.2.0 **fails**: it calls blocking channel and lock APIs (`send_blocking`, `recv_blocking`, `lock_arc_blocking`) that do not exist on that target. It also links SQLite and the PowerSync extension as C code (`powersync_sqlite_nostd`, `rusqlite`) and opens database files, with no browser storage (OPFS or IndexedDB) layer. |
| Rust SDK sync model | Designed around Sync Streams; HTTP streaming only. |
| Web SDK | `@powersync/web` 2.7.1: SQLite (wa-sqlite) and the PowerSync extension compiled to WASM, running in a Web Worker, persisted in OPFS or IndexedDB. Ships a pre-bundled worker for apps that do not use Vite or Webpack. |
| Web SDK from Dioxus | A small ES module bundled with esbuild, loaded at run time with a dynamic `import()`, opened a database in headless Chrome, ran writes and queries, and a watch query saw both the table and the upload queue (`ps_crud`). |

## Decision

**The browser build uses the PowerSync web SDK, through a thin JavaScript
bridge called with `wasm-bindgen`.**

- `toron_frontend/powersync_bridge/` holds the bridge (`src/bridge.js`), its
  pinned dependencies (`@powersync/web`, `esbuild`) and a build script that
  writes the bundled bridge and the SDK worker to
  `toron_frontend/assets/powersync/` (generated, not committed). The app
  serves that folder as a Dioxus asset.
- The bridge only forwards calls; **every value crossing it is a string**
  (SQL, or JSON for parameters, rows, CRUD entries and the sync status). The
  local schema, every SQL statement, the mapping of rows to domain types and
  the upload logic live in Rust, where JSON is parsed into typed records at
  the boundary.
- The Rust side talks to the database through a `LocalDatabase` port (execute
  a batch of statements, run a query, watch a query). The web implementation
  calls the bridge; the repositories, the upload queue and their tests only
  know the port.
- The upload connector (`uploadData`) and the credentials callback
  (`fetchCredentials`) are Rust closures: they reuse the typed backend client,
  the access token and the refresh flow of Phase 3.

## Consequences

- Building the frontend needs **Node.js** (to run `npm ci && npm run build` in
  `powersync_bridge/`) before `dx build` or `dx serve`; CI and the frontend
  Docker image install it. Native `cargo` builds and tests do not.
- The bundle adds about 8 MB of static files (four SQLite WASM variants and the
  worker); browsers load only the variant they use.
- The JavaScript surface is small and typed by convention (strings in and out);
  it is the only untyped code, and it has no logic to test beyond the end-to-end
  tests.
- The client syncs over an HTTP stream, except in WebKitGTK, the web engine of
  the [Linux application](0003-desktop-application.md): it holds back the end of a
  stream until more data comes, up to 20 seconds later, so it uses **WebSocket**.
  Other browsers keep the stream, which passes through every reverse proxy.
- **Native Dioxus builds** cannot use the web SDK. The plan for
  them is the Rust SDK behind the same `LocalDatabase` port, once it is
  supported and tested on those platforms; only that adapter changes. Native
  builds keep the in-memory repositories until then.
- PowerSync is configured with Sync Streams (edition 3, subscribed
  automatically), which both the web SDK and the Rust SDK support; classic
  sync rules are deprecated by the service.

## Alternatives considered

- **Rust SDK in the browser.** Rejected: it does not compile for
  `wasm32-unknown-unknown`, and it has no browser storage layer. Revisit when
  PowerSync announces web support for it.
- **Write our own sync client in Rust** (speaking the PowerSync protocol over
  a WASM SQLite). Far too much protocol and storage work, and it would drift
  from PowerSync's supported clients.
- **A Vite or Webpack frontend build.** Not needed: the SDK's pre-bundled
  worker and one esbuild step are enough, and `dx` stays the only app build.
