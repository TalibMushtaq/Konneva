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
| Frontend | `npm --prefix ui test` | Shell/navigation, dashboard state/guidance, wizard, credentials masking/write-only, network schema fields, settings validation |
| Frontend build | `npm --prefix ui run build` | TypeScript + Vite production bundle |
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
- Profile/config parsing, SSID matching, gateway matching and gateway-only fallback when the SSID is unreadable.
- Provider ID validation and typed provider config.
- URL/header/key-value/email redaction, sentinel values, `tracing` formatter wrapper and log rotation.
- Reducer: internet/no login, portal/one login, invalid credentials/no retry, session limit/no retry, transient backoff, foreign SSID, gateway mismatch, missing provider, stop/cancel, keyring lock/recovery, profile/network changes, session-expiry re-probe, resume and reconnect.
- Property tests: all seven reducer invariants over random event sequences.
- 50-thread login gate: exactly one permit is issued.
- Guarded HTTP client: allowed GET/POST, redirect refusal, public HTTP host refusal, wrong host/port/path, URL userinfo, credential-bearing query refusal, timeout and response-size cap.
- Vault: plaintext file round-trip with literal password check, Unix `0700`/`0600` permissions, corrupt-file redaction, read-back verification, memory-only session guard, plus historical ignored OS-keyring migration tests.
- Conformance: 15 shared JSON scenarios replayed against the reducer, including profile switch during login, gateway mismatch, unreadable SSID, session expiry, missing provider, VPN active and preflight failure.
- Sophos provider: 23 tests covering detection, config/guard rules, request shape, success, invalid, expired, already-authenticated, session limit, data limit (generic), challenge, CDATA, malformed XML, unknown status, HTTP 500, timeout, connection refused, redirect, oversized response, body-leak sentinel and the shared single-POST contract.
- Synthetic portal: a real guarded HTTP request against the local Python mock covers success, invalid, session limit, data limit and unexpected HTML.
- Linux Wi-Fi monitor: `nmcli` terse parsing, escaped colons, SSID/IP/gateway/default-route extraction, VPN detection and source-address TCP preflight. A direct NetworkManager D-Bus backend has live snapshot, D-Bus-vs-nmcli agreement and start/stop tests. The live `nmcli` snapshot is an ignored desktop test and passed on Omarchy/NetworkManager.
- Probes: 204, expected body, wrong body, portal redirect (not followed), portal-root observation, timeout, connection refused, TLS failure and a second-endpoint fallback, all against a mock HTTP server. A live default-probe test is ignored and passed on Omarchy.
- VPN/preflight: active VPN is `NeedsSetup(VpnActive)` with no probe/login; a failed preflight is `NeedsSetup(NetworkUnavailable)` with a notification and no credential request.
- App shell: config round-trip, corrupt backup and validation; compiled-in registry; autostart enable/read-back/disable; IPC DTOs never expose a password; supervisor clean shutdown; tray icon/menu paths compile; single-instance plugin.
- Login timing: automatic login delay stays within 20–30 seconds; manual login remains immediate; single-flight and permanent-failure lockout remain.
- Wi-Fi reconnect policy: starts disarmed; tracks the exact observed campus SSID/interface; disarms on foreign/unknown/VPN network, profile removal and unavailable state; live-snapshot guard refuses activation when another or unreadable Wi-Fi is connected; Windows saved-profile/SSID parsing covered. Hardware activation remains pending.

## Phase 3 probe scenario coverage

| Scenario | Evidence |
|---|---|
| 204 from `generate_204` | `expected_204_is_internet` |
| 200 with the expected body | `expected_body_is_internet` |
| 200 with an unexpected portal body | `wrong_body_is_portal_intercept` |
| Captive-portal redirect | `redirect_is_not_followed` (one request, no follow) |
| Portal root observation | `wrong_body_is_portal_intercept` (fetches `/portal`) |
| Timeout | `timeout_is_no_internet` |
| Connection refused | `connection_refused_is_no_internet` |
| TLS failure | `tls_failure_is_no_internet` |
| First endpoint fails, second succeeds | `second_endpoint_can_succeed_after_a_failure` |
| Live internet probe | `live_default_probe` (ignored, passed on Omarchy) |

## Phase 1 portal scenario coverage

| # | Scenario | Evidence |
|---|---|---|
| 1 | Successful GET/detection | `detects_the_captured_portal_page` |
| 2 | Successful POST login | `success_sends_exactly_one_expected_form`, `shared_contract_success_makes_one_post_with_no_preflight_get` |
| 3 | Invalid credentials, zero retries | `login_status_maps_to_invalid_credentials`, `invalid_credentials_never_retry_automatically` |
| 4 | Expired session | `expired_session_is_a_permanent_credential_failure`, `session_expiry_reprobes_and_logs_in_again`, `session-expiry-recovery.json` |
| 5 | Missing cookies/CSRF | `shared_contract_success_makes_one_post_with_no_preflight_get` |
| 6 | Unexpected HTML | `unexpected_html_is_not_retried` |
| 7 | HTTP 500 | `http_500_is_transient` |
| 8 | Timeout | `timeout_is_transient` |
| 9 | Connection refused | `connection_refused_is_transient_connect` |
| 10 | Redirect to another host | `redirect_block_is_unexpected_and_not_followed` |
| 11 | Already authenticated | `already_authenticated_maps_to_already_authenticated` |
| 12 | Oversized response | `oversized_response_is_not_dumped` |
| 13 | Malformed XML | `malformed_xml_is_unexpected` |
| 14 | Session limit | `session_limit_message_maps_to_permanent_session_limit`, `session-limit-never-retries.json` |
| 15 | Data/usage limit | `data_limit_message_maps_to_blocked` (generic; N/A on the college plan) |

## Phase 1 network scenario coverage (pure parts)

| # | Scenario | Evidence |
|---|---|---|
| 1 | College SSID connected | `internet_connects_without_login`, `portal_triggers_exactly_one_login` |
| 2 | Other SSID, no credentials | `foreign_ssid_never_probes_or_logs_in`, `foreign-ssid-no-credentials.json` |
| 3 | Disconnected | `resume_and_reconnect_restart_with_a_probe` |
| 4 | Reconnect | `resume_and_reconnect_restart_with_a_probe` |
| 5 | Portal requires login | `portal_triggers_exactly_one_login` |
| 6 | Invalid credentials | `invalid_credentials_never_retry_automatically` |
| 7 | Session expires | `session_expiry_reprobes_and_logs_in_again`, `session-expiry-recovery.json` |
| 8 | Internet returns | `internet_return_after_backoff_reconnects` |
| 9 | Firewall/portal unavailable | `internet_return_after_backoff_reconnects`, `transient_failure_schedules_bounded_retry_then_probes` |
| 10 | User stops monitoring | `stop_cancels_and_blocks_further_events`, `stop-cancels-and-blocks.json` |
| 11 | SSID matches, gateway differs | `gateway_mismatch_requires_setup_and_sends_nothing`, `gateway-mismatch-no-credentials.json` |
| 12 | Ethernet + Wi-Fi both up | Guarded-client source-binding tests; full hardware check remains Phase 3 |
| 13 | VPN active | Not pure; detect and explain in Phase 3 (never bypass) |
| 14 | Sleep/resume | `resume_and_reconnect_restart_with_a_probe` |
| 15 | Wi-Fi changes during login | `profile_switch_during_login_cancels_and_probes_the_new_profile`, `profile-switch-cancels-login.json` |

## Recent evidence

| Date | Environment | Test | Result |
|---|---|---|---|
| 2026-12-06 | Omarchy/Hyprland + GNOME Keyring Secret Service | `cargo test -p konneva-vault os_keyring_round_trip -- --ignored` | PASS |
| 2026-12-07 | Omarchy/Hyprland | `cargo test --workspace` | 126 passed, 10 ignored by default |
| 2026-12-07 | Private D-Bus session | `scripts/test-keyring-sessions.sh` | PASS (missing, locked, recreated/orphaned keyring) |
| 2026-12-07 | NetworkManager D-Bus | `cargo test -p konneva-net dbus_ -- --ignored` | PASS (live snapshot, nmcli agreement, start/stop) |
| 2026-12-07 | Probe client | `cargo test -p konneva-net live_default_probe -- --ignored` | PASS (`Internet`) |
| 2026-12-07 | App shell / tray | Omarchy 4.5.0, `tauri dev` | `Konneva` window + `org.kde.StatusNotifierItem`; state transitions in the log; no startup panic |
| 2026-12-07 | `--autostart` | Omarchy 4.5.0 | Window stays hidden; supervisor starts; no panic |
| 2026-12-07 | Second instance | Omarchy 4.5.0 | Second process exits in 71 ms; focus callback runs |
| 2026-12-07 | Autostart `.desktop` | Temp config home | Enable → read-back → disable PASS |
| 2026-12-07 | UI shell | Omarchy 4.5.0 + Tauri | Wizard/dashboard screenshot smoke test; `npm test` 9/9; production build PASS |
| 2026-12-07 | Omarchy/Hyprland | `cargo test --test mock_portal` | PASS (guarded HTTP against the synthetic portal) |
| 2026-12-07 | Omarchy/Hyprland + GNOME Keyring | `cargo test -p konneva-vault os_keyring_round_trip -- --ignored` | PASS |
| 2026-12-07 | Private D-Bus session with a locked login collection | `cargo test -p konneva-vault os_keyring_missing_or_locked_is_typed -- --ignored` | PASS (`Locked`, no auto-unlock, no loop) |
| 2026-12-07 | Private D-Bus session with no Secret Service bus | same ignored test with a missing bus | PASS (`Unavailable`, immediate) |
| 2026-12-07 | Live app login | College Wi-Fi (SSID redacted) | Controlled logout → app `--login-now` with keyring credential | PASS (`LIVE`, 1 attempt, internet restored in 2 s) |
| 2026-12-07 | Automatic recovery | College Wi-Fi (SSID redacted) | Logout while the app remained running (30 s recheck) | PASS (one auto login, `LIVE`) |
| 2026-12-07 | Wi-Fi disconnect/reconnect | College Wi-Fi (SSID redacted) | `nmcli` disconnect/reconnect | PASS (internet/SSID restored, no loop) |
| 2026-12-07 | Wrong password (live) | College Wi-Fi (SSID redacted) | One deliberate wrong password | PASS for `AuthFailed`; found and fixed a retry-on-network-flap bug. Not repeated live to avoid lockout. |
| 2026-12-07 | Gateway change | College Wi-Fi (SSID redacted) | Same SSID, different DHCP gateway | PASS with `useGateway`; fixed-host mode correctly refused |
| 2026-12-07 | Log secret scan | Live app log | Username/password/cookie/Authorization grep | PASS |
| 2026-12-15 | Plaintext vault + login delay + reconnect policy + current Wi-Fi UI | Local workspace | `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `npm --prefix ui test`, `npm --prefix ui run build`, Android `assembleDebug` | PASS (Rust 154 passed, 10 ignored; UI 18 passed; build/APK compile PASS). No physical reconnect/current-Wi-Fi hardware test yet |
| 2026-12-07 | Release artifacts | CI run `47773026282` | Tag `v0.1.0`; `.deb`, `.rpm`, NSIS, checksums | PASS (4 artifacts; checksums verified) |
| 2026-12-07 | Widget pilot artifacts | CI run `47805460053` | Tag `v0.2.0`; `.deb`, `.rpm`, NSIS, checksums | PASS (4 artifacts; checksums verified) |
| 2026-12-07 | Ubuntu package | Ubuntu 24.04 Docker | Install/remove `.deb` | PASS (binary/desktop/icons; no GUI/login) |
| 2026-12-07 | Fedora package | Fedora Docker | Install/remove `.rpm` | PASS (binary/desktop/icons; no GUI/login) |
| 2026-12-07 | Unsigned pilot | GitHub pre-release | `v0.1.0` assets + `SHA256SUMS.txt` | PUBLISHED (Windows SmartScreen/install still pending) |
| 2026-12-07 | Unsigned pilot v0.2.0 | GitHub pre-release | `v0.2.0` widget assets + `SHA256SUMS.txt` | PUBLISHED (Windows SmartScreen/install still pending) |
| 2026-12-07 | Windows Wi-Fi pilot v0.2.1 | CI run `47816640280` | Tag `v0.2.1`; Windows monitor + Wi-Fi scan + portal-host guide | PASS (build/checksums; Windows runtime/login still pending) |
| 2026-12-07 | Windows Wi-Fi detection fix v0.2.2 | Release workflow `47825785268` | Tag `v0.2.2`; SSID fallback + UTF-16 + scan banner | PASS (build/checksums; Windows runtime still pending) |
| 2026-12-08 | v1.0.0 release | Release workflow `v1.0.0` | Tag `v1.0.0`; per-OS guides, presence, SSID variants, Android UI | Build/checksums PASS; physical Android login pending |

This is component evidence, not a full app support claim. See [`device-test-log.md`](device-test-log.md).

## Adding a test

1. Put pure tests in the relevant crate.
2. Use synthetic fixtures or a mock HTTP server; never the real portal.
3. Add a conformance scenario if the behaviour is shared across apps.
4. Run the full workspace suite and record counts.
5. Update this file if the test layer or command changes.
