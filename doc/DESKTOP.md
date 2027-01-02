# Desktop application

`toron_desktop/` is the Linux application: a window on the web frontend of the user's
own server. [ADR 0003](adr/0003-desktop-application.md) explains this choice, and
[DevOps](DEVOPS.md#installable-packages) describes the packages.

## Server address

The application asks for the address on the first start and remembers it. The
`Serveur` menu changes it later.

| Source | Use |
| --- | --- |
| Address form | Saved in `~/.config/toron/settings.json` (`{"server_url": "https://…"}`) |
| `TORON_SERVER_URL` | Replaces the saved address for one run, for tests and scripts |

- HTTPS is required, except on `localhost` and loopback addresses. Without a scheme,
  `https://` is assumed (`http://` on this computer).
- The certificate must be trusted by the system. Install the authority of a
  self-signed certificate in the system first.
- On `http://localhost`, the user signs in at every start unless the backend runs with
  `REFRESH_COOKIE_SECURE=false`: WebKitGTK refuses `Secure` cookies over HTTP.

Before opening a server, the application calls `GET /api/health` and explains what is
wrong when it does not answer. Pages already open stay usable: a reload replaces them
only once the server answers, and cancelling a change of server returns to them.

Cookies and the local database are in `~/.local/share/toron/`, which only the user can
open. One instance runs at a time, because two would overwrite each other's cookies: a
second start says so in a dialog, like any other startup error.

## Structure

| File | Role |
| --- | --- |
| `connection.rs` | Decides what to show, as a function from events to effects, without input or output |
| `window.rs` | Carries out the effects: window, menu, web views |
| `server_address.rs`, `server_probe.rs`, `settings.rs`, `instance_lock.rs` | Address rules, health check, saved address, single instance |
| `ipc.rs`, `local_page.rs`, `assets/local_page.html` | The application's own page and its messages |
| `startup_error.rs` | Startup errors and their dialog |
| `labels.rs` | French texts |

Pages of the server cannot send messages to the application, and links to other sites
open in the browser.

## Run and check

Install the system libraries (Debian, Ubuntu, Linux Mint):

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev xvfb
```

From `toron_desktop/`:

```bash
TORON_SERVER_URL=http://localhost:8000 cargo run
```

```bash
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
```

```bash
xvfb-run cargo test --locked -- --include-ignored
```

Without `--include-ignored`, the tests that open the window are skipped.
