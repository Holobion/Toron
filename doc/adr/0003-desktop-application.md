# ADR 0003: Linux application as a window on the server's web frontend

- **Status:** accepted
- **Date:** 2027-01-02
- **Roadmap:** story 11.2, "Desktop builds"

## Context

A native Dioxus build of `toron_frontend` starts, but it cannot use the PowerSync
web SDK ([ADR 0002](0002-powersync-client.md)): tasks stay in memory and never reach
the server. The PowerSync Rust SDK was still in beta in December 2026.

A trial opened the web frontend in WebKitGTK, the engine Dioxus uses on Linux.
Sign-in, the session, the local database (IndexedDB), live updates and changes made
while the server is down all work over HTTPS, once PowerSync uses WebSocket.

## Decision

`toron_desktop` is a small separate application built on `tao` and `wry`, the window
and web view libraries of Dioxus. It asks for the server address, checks the server,
then shows its web frontend.

- It is not a Dioxus application, because `dioxus-desktop` sends every `http(s)`
  page to the external browser and gives its web view a channel to the process.
- The pages of a server have no such channel. Only the application's own page has one.

## Consequences

- The interface always matches the version of the server, without updating the application.
- The server must be reachable **when the application starts**. Once open, it
  keeps working offline. Story 11.1 (service worker) would lift this limit.
- The server must use HTTPS, except on `localhost`: web engines refuse the local
  database to other plain HTTP pages.
- A server older than this decision synchronizes up to 20 seconds late.
- Windows can follow the same design. iOS needs another look: Apple may refuse an
  application that only shows a website.

## Alternatives considered

- **Native Dioxus interface with the PowerSync Rust SDK.** Starts offline, but
  needs a second database adapter on a beta SDK. Revisit when it is stable.
- **Address fixed when building.** Rejected: everyone hosts their own server.
