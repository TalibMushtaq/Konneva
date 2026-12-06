# Testing

**Automated tests never contact the real college portal.** They use synthetic fixtures, mock HTTP, or pure state-machine scenarios.

## Layers

| Layer | Command | Covers |
|---|---|---|
| Rust unit/integration | `cd src-tauri && cargo test --workspace` | Types, redaction, reducer, backoff, guard rules, future provider parsing |
| Rust formatting | `cargo fmt --all --check` | Style |
| Rust linting | `cargo clippy --workspace --all-targets -- -D warnings` | Common bugs and unsafe patterns |
| Core dependency guard | `scripts/check-core-deps.sh` | Pure crates must not pull in Tauri/keyring/Windows/zbus/reqwest/tokio |
| Secret scan | `scripts/check-no-secrets.sh` | Raw captures, tokens, private keys, common credential formats |
| Synthetic portal smoke test | CI | Mock portal routes and responses |
| HAR report smoke test | CI | Redacted report generation does not leak values |
| Frontend | TBD | Screens, forms, password write-only, status rendering |
| Desktop E2E | TBD (`tauri-driver` where practical) | Window lifecycle, tray menu, exit cleanup |
| Real hardware | Manual | Wi-Fi, keyring, tray, autostart, install, sleep/resume |

## Rules

- No real portal, credentials, cookies or portal bodies in automated tests.
- A test is “passed” only if it ran; record passed/failed/skipped counts.
- A platform is supported only with a row in [`device-test-log.md`](device-test-log.md).
- A provider is supported only with fixtures, contract tests, a live test and a device-log row.
- Sentinel credentials must never appear in logs. Add the test when the logging layer lands.
- VM results never prove Wi-Fi hardware behaviour. Label them.
- Do not weaken an invariant test to make a bug pass; fix the code or document why the scenario is wrong.

## Current core test areas

- Credential `Debug`/`Display` redaction.
- Profile/config parsing and SSID matching.
- Provider ID validation and typed provider config.
- URL/header redaction.
- Reducer: internet/no login, portal/one login, invalid credentials/no retry, session limit/no retry, transient backoff, foreign SSID, stop/cancel, keyring lock/recovery, profile changes.
- Property test: no double login, no login from forbidden states.
- Guarded HTTP client: allowed GET/POST, redirect refusal, public HTTP host refusal, wrong host/port/path, URL userinfo, credential-bearing query refusal, timeout and response-size cap.
- Vault: memory-only session round-trip, credential encode/decode, missing entries, typed error statuses. The real OS keyring round-trip is an ignored test and must be run on a desktop session.
- Conformance: shared JSON scenarios replayed against the reducer (`cargo test -p konneva-state --test conformance`).
- Sophos provider: detection, config validation, request shape, `LIVE` success, `LOGIN` invalid, `CHALLENGE`, CDATA status, HTTP 500, timeout and unexpected HTML.
- Linux Wi-Fi monitor: `nmcli` terse parsing, escaped colons, SSID/IP/gateway/default-route extraction, and source-address TCP preflight. The live `nmcli` snapshot is an ignored desktop test and passed on Omarchy/NetworkManager.

## Recent evidence

| Date | Environment | Test | Result |
|---|---|---|---|
| 2026-12-06 | Omarchy/Hyprland + GNOME Keyring Secret Service | `cargo test -p konneva-vault os_keyring_round_trip -- --ignored` | PASS |

This is component evidence, not a full app support claim. See [`device-test-log.md`](device-test-log.md).

## Adding a test

1. Put pure tests in the relevant crate.
2. Use synthetic fixtures or a mock HTTP server; never the real portal.
3. Add a conformance scenario if the behaviour is shared across apps.
4. Run the full workspace suite and record counts.
5. Update this file if the test layer or command changes.
