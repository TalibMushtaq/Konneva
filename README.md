# Konneva

<img src="assets/branding/konneva-icon.png" alt="Konneva app icon" width="128" align="right" />

Konneva is a small, always-resident desktop app that keeps you signed in to captive-portal Wi-Fi. It detects the configured network, checks whether real internet access exists, detects the captive portal, logs in with credentials stored unencrypted in its private app-data file, and recovers after Wi-Fi reconnects or portal session expiry — without opening a browser. On Windows and Linux it can also reactivate the previously used campus OS Wi-Fi profile after a dropout, but never overrides another connected Wi-Fi network.

**Status: v1.1.0 (2026-12-15).** Windows 11, Omarchy/Arch and Android are available from <https://konneva.dartalib.tech> and the [v1.1.0 release](https://github.com/TalibMushtaq/Konneva/releases/tag/v1.1.0). The Windows installer is still **unsigned** (SmartScreen warns); signing is deferred because there is no budget. Android is a sideloaded pilot with a foreground service and notification. Windows 11 was verified with v1.0.1 on the owner’s machine for install, SmartScreen, tray, keyring, autostart, uninstall and login; Omarchy is verified for install, launch and live login. Ubuntu/Fedora desktop testing and the AUR submission remain paused. The v1 website adds per-OS install guides, a live anonymous active/device count, and Android status/settings screens. Live login, wrong-password handling, Wi-Fi reconnect and app restart are verified on Omarchy; a manual screen-reader pass and a physical Android portal login remain pending. Campus SSIDs with band suffixes (for example “Alvas WiFi” and “Alvas WiFi 5G (T)”) now match and update automatically.

## What v1 will do

- Ship **Windows 11**, **Omarchy 4 / Arch** and **Android 8+** in v1. Windows 10 22H2 is best-effort. Ubuntu/Fedora desktop and non-Omarchy Arch desktops are built but paused until GUI/tray/login testing is complete.
- The **Android APK** is sideloaded and runs as a foreground service with an ongoing notification.
- Support **Sophos** as the first captive-portal provider.
- Store credentials unencrypted in a private per-user `credentials.json` file so a shared campus login does not depend on an OS keyring unlock. One-time migration imports readable legacy keyring entries and removes them after read-back verification.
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
- Encrypt credentials at rest, send them to a cloud account, or include them in anonymous counts. Local credential storage is intentionally plaintext and protected only by user-profile/file permissions.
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
Android APK: <https://github.com/TalibMushtaq/Konneva/releases/download/v1.1.0/Konneva-1.1.0-android.apk>

GitHub release: <https://github.com/TalibMushtaq/Konneva/releases/tag/v1.1.0>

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
docs/keyring.md               Credential storage, legacy keyring migration and cleanup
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

- The normal store is a plaintext JSON file at `credentials.json` in Konneva’s per-user app-data directory (`~/.local/share/konneva/` on Linux, `%LOCALAPPDATA%\Konneva\` on Windows, private Android SharedPreferences on Android).
- This is deliberate: the shared campus password is not treated as a secret, and users should not need to unlock a keyring just to log in.
- Saves are still written atomically and **read back**; success is not reported until the read-back matches. Unix directories use `0700` and files use `0600`.
- On upgrade, readable OS keyring entries are imported once. The old keyring entry is removed only after the plaintext write verifies. Locked or unavailable keyrings leave the old entry untouched and ask the user to save once.
- Clearing credentials removes both the plaintext entry and any remaining legacy keyring entry.
- The UI can write a password but never read it back. Logs and status messages still redact credentials.
- Android migrates its old AndroidKeyStore-encrypted preference to private plaintext SharedPreferences and disables backups.

See [`docs/keyring.md`](docs/keyring.md) for storage details, migration and cleanup.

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

The shell owns one supervisor task: it runs the reducer, starts the Wi-Fi monitor, probes, logs in through the guarded client, schedules timers, and updates the tray/UI from one shared status snapshot. Automatic logins wait one random 20–30 seconds and remain single-flight; there is no local hourly cap or cooldown. Manual “Log in now” stays immediate. IPC commands cover status, fresh current Wi-Fi details, monitoring, login, credentials (write-only password), profiles, providers, settings, logs and quit. On Windows/Linux the supervisor also reconnects only to the exact previously connected campus SSID, cancels if any other Wi-Fi is connected, and requires an existing OS-saved profile. Logs are redacted and size-rotated; autostart lives in [`docs/autostart.md`](docs/autostart.md).

The only non-portal network requests are a best-effort, notify-only update check against a small version manifest on GitHub and an optional anonymous presence heartbeat used for the public “active now” count. The heartbeat sends only a random install ID, platform and version; it never sends credentials, username, SSID or portal data, and it can be disabled in Settings. The update check only offers a link to the release page; it never downloads or installs anything.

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
