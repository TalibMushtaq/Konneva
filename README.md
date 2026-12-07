# Konneva

<img src="assets/branding/konneva-icon.png" alt="Konneva app icon" width="128" align="right" />

Konneva is a small, always-resident desktop app that keeps you signed in to captive-portal Wi-Fi. It detects the configured network, checks whether real internet access exists, detects the captive portal, logs in with credentials stored in the OS keyring, and recovers after Wi-Fi reconnects or portal session expiry — without opening a browser.

**Status: Phase 7 — the first Windows distribution is an unsigned pilot, published as a GitHub pre-release at https://github.com/TalibMushtaq/Konneva/releases/tag/v0.2.3 and on the website https://konneva.dartalib.tech with SHA-256 checksums. Signing is deferred because there is no budget; review by 2027-03-31. The `.deb`/`.rpm` install in Ubuntu/Fedora containers, but GUI/tray/login are not tested; Windows 11 is verified on the owner’s machine: install, SmartScreen, tray, keyring, autostart and uninstall all work. Linux desktop testing and the AUR submission are paused for now.** Live login/recovery, wrong-password handling, Wi-Fi reconnect and app restart are verified on Omarchy. The compact widget and expanded dashboard are verified at 125% scale; a manual screen-reader pass remains. The `0.2.3` pilot adds a Windows Wi-Fi monitor and a guided Wi-Fi scan/setup flow. The Omarchy/Arch package is published as a direct release asset; other Linux desktop testing and AUR submission are paused for now. The portal’s generic invalid-credential response is verified live; maximum-login-limit and user-agent checks still need controlled confirmation, and the college plan has no data/usage-limit response. The campus gateway changes per connection, so new profiles use the current private gateway while still requiring the SSID match.

## What v1 will do

- Target **Windows 11** and **Linux**. Linux v1 support is **Arch/Omarchy 4, Ubuntu LTS and Fedora** (GNOME/KDE desktop environments); KDE remains best-effort. Windows 10 22H2 is best-effort.
- A sideloaded **Android 8+ pilot APK** is available; it runs as a foreground service with an ongoing notification.
- Support **Sophos** as the first captive-portal provider.
- Store credentials in the OS keyring (Windows Credential Manager / Linux Secret Service), with an in-memory “this session only” fallback.
- Detect Wi-Fi changes, probe connectivity, authenticate through a guarded HTTP client, and recover after legitimate reconnect or session expiry.
- Live in the system tray as a compact, frameless widget that opens above the
  taskbar; expand it into the full dashboard or hide it with one click. Start at
  login is optional.
- Notify when a newer GitHub release exists and open its download page. The app
  never downloads or installs updates automatically.
- Be distributed to other students, so releases need signing, checksums, install docs and an honest support matrix.

## What v1 will not do

- Bypass the firewall, keep a session alive artificially, or circumvent portal timeouts.
- Send credentials to any network other than the matched profile.
- Store credentials in plaintext, telemetry or a cloud account.
- Load dynamic third-party provider code or auto-update itself. A notify-only
  version check links to GitHub releases; it does not download or install.
- Render portal HTML inside the app.

## Supported today

This is deliberately stricter than “it builds”:

| Platform / desktop | Status |
|---|---|
| Omarchy 4.5 / Hyprland | Live login/recovery/reconnect/tray/keyring/autostart/UI verified on a dev build; compact widget at 125% scale; direct `.pkg.tar.zst` published and installed |
| Ubuntu LTS / GNOME | `.deb` install/remove verified in an Ubuntu 24.04 container; GUI/tray/login pending |
| Fedora / GNOME | `.rpm` install/remove verified in a Fedora container; GUI/tray/login pending |
| Arch + GNOME/KDE | Package/desktop/tray tests pending |
| Windows 11 | **Verified** on the owner’s machine: install, SmartScreen, tray, keyring, autostart, uninstall and login |
| Windows 10 22H2 | Best-effort, untested |

Provider: **Sophos/Cyberoam** only. Login success and invalid credentials are
verified live; maximum-login-limit and natural session expiry remain pending.
See [`docs/support-matrix.md`](docs/support-matrix.md).

## Install

Website: <https://konneva.dartalib.tech>  
Android APK: <https://github.com/TalibMushtaq/Konneva/releases/download/v0.2.3/Konneva-0.2.3-android.apk>  
GitHub release: <https://github.com/TalibMushtaq/Konneva/releases/tag/v0.2.3>

- [`docs/install.md`](docs/install.md)
- [`docs/uninstall.md`](docs/uninstall.md)
- [`docs/unsigned-pilot.md`](docs/unsigned-pilot.md)

The pilot is limited and unsigned. Verify its SHA-256 and expect a Windows
SmartScreen warning. Signing is deferred because there is no budget.

## Repository layout

```text
src-tauri/                    Tauri app package + Rust workspace
src-tauri/src/                Shell: supervisor, tray, config, autostart, IPC
src-tauri/crates/             Core, provider, network, vault and testkit crates
ui/                           Vite + React + TypeScript dashboard
website/                      Next.js download/landing page (Vercel, no API routes)
android/                      Kotlin Android pilot (foreground service + notification)
assets/branding/              App icon source files
docs/design/                  Original widget mockup (not shipped)
docs/protocol-sophos.md       Phase 0 protocol document (draft)
docs/phase-0/                 Capture guide and Phase 0 checklist
docs/fixtures/sophos/         Sanitized and synthetic fixtures
docs/device-test-log.md       Test evidence log
docs/stack-decision.md        D0 spike result template
docs/toolchain.md             Verified tool versions and prerequisites
docs/keyring.md               Keyring backends, diagnostics and troubleshooting
docs/network.md               Wi-Fi monitors, probes, VPN and source binding
docs/autostart.md             Windows/Linux autostart and Hyprland notes
docs/install.md               Install guide for Windows and Linux
docs/uninstall.md             Uninstall and local-data cleanup
docs/support-matrix.md        Honest tested-platform matrix
docs/unsigned-pilot.md        Pilot scope, warnings, replacement plan
docs/release-process.md       Build, sign, checksum and publish process
docs/release-audit.md         Phase 8 hardening/release audit evidence
docs/threat-model.md          Threat model (draft)
docs/conformance/              Shared state-machine scenario format
packaging/                    Windows/Linux packaging and signing notes
tools/mock-portal/            Local synthetic Sophos-like portal for development
scripts/                      HAR report, sanitization and secret-scan helpers
```

## Phase 0 — portal discovery

Phase 0 answers the questions the implementation must not guess:

1. What does the real Sophos portal look like on the college network?
2. What are the exact detection, login, success, failure and expiry behaviours?
3. Which values must remain configurable in a network profile?

Start with [`docs/phase-0/README.md`](docs/phase-0/README.md), then fill in [`docs/protocol-sophos.md`](docs/protocol-sophos.md). The [`scripts/har-report.py`](scripts/har-report.py) helper turns a browser HAR into a redacted summary of methods, paths, statuses, field names and redirects without printing credentials or bodies.

**This is the current critical path.** The next code step is the Sophos provider, and it stays blocked until the capture answers the protocol questions.

**Safety rules:**

- Use a test account if possible and check the college’s acceptable-use policy. **Automated login is confirmed allowed (2026-12-07); no dedicated test account was provided, so failure tests use the owner’s account only with explicit approval.**
- Do not commit raw captures, HAR files, cookies, credentials or unredacted screenshots.
- Capture read-only; do not probe other networks or attempt unauthorized access.
- One wrong-password attempt is enough to learn the failure message; never loop.
- The synthetic fixtures and mock portal in this repo are not claims about the real portal.

## Credential storage

- OS keyring first: Windows Credential Manager or Linux Secret Service through explicit `keyring-core` stores.
- Saves are written and then **read back**; success is not reported until the read-back matches.
- A read-only self-test writes, reads and deletes a random sentinel entry at startup.
- A locked Secret Service collection is detected before the store can auto-unlock it; a missing service returns `Unavailable`. Neither state is retried automatically.
- If the keyring is locked or unavailable, the app can use a **memory-only session vault**. That mode never writes credentials to disk, but it means the password must be entered again after an app restart.
- There is no plaintext file fallback.
- The UI can write a password but never read it back.

See [`docs/keyring.md`](docs/keyring.md) for the backend names, diagnostics, session-only trade-off and Omarchy troubleshooting.

## Development

The stack is **Tauri 2.13 + Rust 2024 + React 19 + TypeScript + Vite**. The Tauri app package and Rust workspace live in `src-tauri/`; the dashboard is `ui/`. Verified tool versions and platform prerequisites are in [`docs/toolchain.md`](docs/toolchain.md). The window starts hidden and is shown from the tray; debug builds and first-run/no-tray cases show it. `--autostart` starts minimized. Closing the window hides it and leaves the supervisor running. On Hyprland a session-only rule makes the widget float at the bottom-right; see [`docs/install.md`](docs/install.md#hyprland--omarchy-widget-placement).

On a fresh clone, run `npm --prefix ui ci && npm --prefix ui run build` before the Rust commands: the Tauri context embeds `ui/dist` at compile time.

```bash
# Rust workspace
cd src-tauri
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit

# Dashboard
npm --prefix ui ci
npm --prefix ui test
npm --prefix ui run build

# Desktop shell (Vite on :1420 + Tauri window)
cd src-tauri && ../ui/node_modules/.bin/tauri dev

# Start minimized (tray)
cd src-tauri && cargo run -- --autostart
```

The shell owns one supervisor task: it runs the reducer, starts the Wi-Fi monitor, probes, logs in through the guarded client, schedules timers, and updates the tray/UI from one shared status snapshot. IPC commands cover status, monitoring, login, credentials (write-only password), profiles, providers, settings, logs, keyring retry and quit. Logs are redacted and size-rotated; autostart lives in [`docs/autostart.md`](docs/autostart.md).

The only non-portal network request is a best-effort, notify-only update check against a small version manifest on GitHub. It sends no credentials, username, SSID or telemetry, and it only offers a link to the release page; it never downloads or installs anything.

The Linux Wi-Fi backend uses `nmcli` for an event stream plus a 15-second poll fallback. A direct NetworkManager D-Bus backend is also available behind the same `WifiMonitor` trait. The monitor returns SSID, IPv4, gateway, interface, default-route and VPN state. Probes are credential-free and bound to the Wi-Fi IPv4; they contact third-party connectivity endpoints, which is documented in [`docs/network.md`](docs/network.md). A source-address TCP preflight checks the portal path before credentials, and an active VPN or failed preflight stops the flow with a setup message instead of bypassing it.

The synthetic mock portal is still the only safe way to exercise the full HTML/login flow locally:

```bash
tools/mock-portal/run.sh
# then open http://127.0.0.1:8090/
```

## Signing and distribution

Because other students will install Konneva, a public release will need:

- a signed Windows installer **and** executable, timestamped and verified;
- versioned Linux packages for **Arch/Omarchy 4, Ubuntu LTS and Fedora**;
- SHA-256 checksums and install/uninstall docs;
- a support matrix that lists only tested OS/desktop/provider combinations.

Releases are hosted on **GitHub Releases**; the AUR package is prepared but submission is paused until an AUR account is available. The first Windows distribution is an **unsigned pilot**; signing is deferred because there is no budget. See [`docs/unsigned-pilot.md`](docs/unsigned-pilot.md), [`docs/install.md`](docs/install.md), [`docs/uninstall.md`](docs/uninstall.md), [`docs/support-matrix.md`](docs/support-matrix.md), [`docs/release-process.md`](docs/release-process.md) and [`packaging/windows/README.md`](packaging/windows/README.md).

## License

[MIT](LICENSE) © 2026 Talib Mushtaq.

## Disclaimer

Konneva is an independent project. It is not affiliated with or endorsed by Sophos. Use it only on networks where automated authentication is permitted.
