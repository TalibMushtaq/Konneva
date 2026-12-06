# Konneva

<img src="assets/branding/konneva-icon.png" alt="Konneva app icon" width="128" align="right" />

Konneva is a small, always-resident desktop app that keeps you signed in to captive-portal Wi-Fi. It detects the configured network, checks whether real internet access exists, detects the captive portal, logs in with credentials stored in the OS keyring, and recovers after Wi-Fi reconnects or portal session expiry — without opening a browser.

**Status: Phase 0 — fresh logout→login verified; Sophos provider and Linux Wi-Fi monitor implemented; live failure/limit/expiry tests pending.** There is no working application yet. The repository contains the Phase 0 capture, branding assets, the pure Rust core crates (`konneva-types`, `konneva-provider-api`, `konneva-state`, `konneva-redact`, `konneva-provider-sophos`), the guarded HTTP client and Linux Wi-Fi monitor (`konneva-net`), and the credential vault (`konneva-vault`). The provider is built against the captured `/login.xml` protocol and sanitized fixtures; invalid-password, session-limit and expiry captures are still pending.

## What v1 will do

- Target **Windows 11** and **Linux**. Linux v1 support is **Arch/Omarchy 4, Ubuntu LTS and Fedora** (GNOME/KDE desktop environments); KDE remains best-effort. Windows 10 22H2 is best-effort.
- Support **Sophos** as the first captive-portal provider.
- Store credentials in the OS keyring (Windows Credential Manager / Linux Secret Service), with an in-memory “this session only” fallback.
- Detect Wi-Fi changes, probe connectivity, authenticate through a guarded HTTP client, and recover after legitimate reconnect or session expiry.
- Run from the system tray, with optional start at login and a lazy dashboard window.
- Be distributed to other students, so releases need signing, checksums, install docs and an honest support matrix.

## What v1 will not do

- Bypass the firewall, keep a session alive artificially, or circumvent portal timeouts.
- Send credentials to any network other than the matched profile.
- Store credentials in plaintext, telemetry or a cloud account.
- Load dynamic third-party provider code or auto-update itself.
- Render portal HTML inside the app.

## Repository layout

```text
src-tauri/                    Rust workspace and (later) Tauri shell
assets/branding/              App icon source files
docs/protocol-sophos.md       Phase 0 protocol document (draft)
docs/phase-0/                 Capture guide and Phase 0 checklist
docs/fixtures/sophos/         Sanitized and synthetic fixtures
docs/device-test-log.md       Test evidence log
docs/stack-decision.md        D0 spike result template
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

- Use a test account if possible and check the college’s acceptable-use policy.
- Do not commit raw captures, HAR files, cookies, credentials or unredacted screenshots.
- Capture read-only; do not probe other networks or attempt unauthorized access.
- One wrong-password attempt is enough to learn the failure message; never loop.
- The synthetic fixtures and mock portal in this repo are not claims about the real portal.

## Credential storage

- OS keyring first: Windows Credential Manager or Linux Secret Service through explicit `keyring-core` stores.
- Saves are written and then **read back**; success is not reported until the read-back matches.
- A read-only self-test writes, reads and deletes a random sentinel entry at startup.
- If the keyring is locked or unavailable, the app can use a **memory-only session vault**. That mode never writes credentials to disk, but it means the password must be entered again after an app restart.
- There is no plaintext file fallback.
- The UI can write a password but never read it back.

## Development

The planned stack is **Tauri 2.13 + Rust 2024 + React 19 + TypeScript + Vite**. The pure core workspace exists under `src-tauri/`; the Tauri shell and UI will be added after the D0 spike and Phase 0 capture. See [`docs/stack-decision.md`](docs/stack-decision.md) and [`docs/decisions.md`](docs/decisions.md).

```bash
cd src-tauri
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The initial Linux Wi-Fi backend uses `nmcli` for an event stream plus a 15-second poll fallback. A direct NetworkManager D-Bus backend can replace it behind the same `WifiMonitor` trait later. The monitor returns SSID, IPv4, gateway, interface and default-route state; a source-address TCP preflight checks the portal path before credentials.

For now, the only runnable tool is the synthetic mock portal:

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

Releases will be hosted on **GitHub Releases**, with an **AUR** package for Arch. Windows signing is deliberately deferred until before Phase 7. See [`docs/decisions.md`](docs/decisions.md) and [`packaging/windows/README.md`](packaging/windows/README.md).

## License

[MIT](LICENSE) © 2026 Talib Mushtaq.

## Disclaimer

Konneva is an independent project. It is not affiliated with or endorsed by Sophos. Use it only on networks where automated authentication is permitted.
