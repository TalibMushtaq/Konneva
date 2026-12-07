# Hardening and release audit

**Date:** 2026-12-07  
**Scope:** unsigned pilot `v0.1.0`; Phase 8 security/release checklist.  
**Verdict:** pilot is releasable as a **limited unsigned pilot**; this is **not**
a final signed v1.0 release.

## Automated checks

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | PASS |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| Rust tests | `cargo test --workspace` | **128 passed, 10 ignored** |
| Frontend tests | `npm --prefix ui test` | **9/9 passed** |
| Frontend build | `npm --prefix ui run build` | PASS |
| npm audit (prod) | `npm audit --omit=dev --audit-level=moderate` | 0 vulnerabilities |
| Cargo advisories | `cargo audit` | PASS (after patching `serde_json` 1.0.154 → 1.0.157 for RUSTSEC-2026-0649; 4 allowed unmaintained warnings in the zbus stack) |
| Licenses/bans/sources | `cargo deny check` | PASS |
| Core dependency guard | `scripts/check-core-deps.sh` | PASS |
| Explicit keyring stores | `scripts/check-vault-stores.sh` | PASS |
| Secret scan | `scripts/check-no-secrets.sh` | PASS (heuristic) |
| Sentinel redaction | `konneva-redact` tests | PASS |

## Threat-model checks

| Item | Evidence |
|---|---|
| No plaintext credentials in config/logs | Config contains profiles/settings only; grep for password/token/cookie/secret fields is clean; live log grep for the real username/password is clean |
| App-data permissions | `~/.config/konneva` and logs directory `0700`; `config.json` and `konneva.log` `0600` on Linux |
| Real OS keyring in release build | `keyring-core` + `zbus-secret-service-keyring-store`/`windows-native-keyring-store`; no mock/plaintext store |
| No auto-update / credential telemetry | No updater crate/plugin, no analytics/Sentry; only the optional anonymous presence heartbeat, which sends no credentials/SSID |
| Minimal plugins | No shell/fs/http Tauri plugins; only `tauri-plugin-single-instance`. On Hyprland the Linux build calls fixed-argument `hyprctl eval` only to float/place the widget; opt out with `KONNEVA_DISABLE_HYPRLAND_RULE=1` |
| Capabilities | `core:event:default` plus `core:window:allow-start-dragging` for the frameless widget; custom IPC commands registered explicitly |
| CSP | `default-src 'self'`, IPC connect only, no remote scripts, no `eval` |
| Portal HTML not rendered | UI never loads portal URLs; “Open portal” uses the system browser |
| Redirects/proxies disabled | Guarded client and probe tests |
| HTTP risk disclosed | Wizard requires acceptance; dashboard/credentials/help/README warnings |
| Credential retry safety | Reducer tests: invalid/session limit/blocked never auto-retry; failed profile survives disconnect/reconnect; 10 s minimum |
| Single login in flight | `LoginGate` 50-thread test + reducer invariants |
| VPN/multi-homed | `vpn_active` → `NeedsSetup(VpnActive)`; clients bind to Wi-Fi IPv4; preflight failure stops before credentials |
| SmartScreen | **Pending:** unsigned pilot has no signature; Windows hardware test not run |
| Second-person install | **Pending:** external person has not installed from the docs yet |

## Release artifact verification

`v0.1.0` pre-release assets:

| Artifact | SHA-256 |
|---|---|
| `Konneva_0.1.0_x64-setup.exe` | `cfb9ef61b3eb8e860e78229e8a965853e64267ea59135cd0fc739468d00068ee` |
| `Konneva_0.1.0_amd64.deb` | `e0db38ea11e88601baf0a2ad96c8b332c923fd37edbe62ccf73f569e7bbca82c` |
| `Konneva-0.1.0-1.x86_64.rpm` | `20c6812cf78523c64aa17f42a5974f907b42a723a6df5307f64fd4a9a1c8a014` |

- Checksums verified locally before upload and against the release assets.
- `UNSIGNED-PILOT.txt` is attached to the release.
- No code signature is present by design; OV/signing is deferred for budget.
- `.deb`/`.rpm` install/remove passed in Ubuntu 24.04/Fedora containers; GUI,
  tray and portal login on those distros are still unverified.
- Windows NSIS has **not** been installed or launched.

## Release checklist status

| Item | Status |
|---|---|
| Automated tests/builds | PASS |
| No secrets in repo/logs | PASS |
| Explicit keyring stores | PASS |
| No auto-update/credential telemetry/dynamic plugins | PASS |
| CSP/capabilities minimal | PASS |
| Unsigned pilot labelled + checksums | PASS |
| Signed installer verified | N/A / deferred (pilot) |
| Clean Windows 11 install/launch/SmartScreen | **PENDING** |
| Ubuntu/Fedora GUI/tray/login | **PENDING** |
| AUR package submitted | **PENDING** |
| Second-person install from docs | **PENDING** |

## v0.2.0 widget addendum

The compact-widget build was released as `v0.2.0` on 2026-12-07.

| Check | Result |
|---|---|
| Rust tests | **131 passed, 10 ignored** |
| Frontend tests | **13/13 passed** |
| CI (`47800935316`) | PASS |
| Release workflow (`47805460053`) | PASS: `.deb`, `.rpm`, NSIS, checksums |
| Release assets | Verified SHA-256; unsigned pre-release |
| Capabilities | `core:event:default` + `core:window:allow-start-dragging` |
| Windows install/SmartScreen | **PENDING** (hardware) |
| Ubuntu/Fedora GUI/tray/login | **PENDING** (hardware) |

`v0.2.0` adds the compact taskbar widget, dashboard re-theme and Hyprland
floating/placement. It does not change the security posture; the Windows
hardware pass remains the release gate.

## v0.2.1 Windows Wi-Fi addendum

The guided-setup build was released as `v0.2.1` on 2026-12-07.

| Check | Result |
|---|---|
| Rust tests | **138 passed, 10 ignored** |
| Frontend tests | **15/15 passed** |
| CI (`47815687842`) | PASS, including `rust-windows` |
| Windows Wi-Fi backend | `WindowsWifiMonitor` + `scan_wifi`; PowerShell/netadapter and `netsh` |
| Windows runtime/login | **PENDING** (hardware) |
| Capabilities | unchanged from v0.2.0 |

The Windows backend reads the active Wi-Fi adapter, SSID, IPv4 address, gateway,
default route and VPN state, and lists nearby networks for setup. The setup
wizard requires a verified connection to the chosen SSID. These paths compile
on Windows but still need a real Windows 11 install/login run.

## v0.2.2 Wi-Fi detection addendum

The Windows SSID detection fix was released as `v0.2.2`.

- Rust tests: **140 passed, 10 ignored**
- Frontend: **15/15 passed**
- Release workflow `47825785268`: PASS
- Windows compile CI: PASS
- Windows runtime/SSID test: **PENDING**

The query now falls back to `netsh wlan show interfaces` for the SSID, handles
UTF-16 PowerShell output, and logs the PowerShell failure. The setup banner uses
the fresh scan result rather than only the status snapshot.

## v0.2.3 update/fleet addendum

`v0.2.3` adds the notify-only update check and login traffic guards.

- Rust tests: **145 passed, 10 ignored**
- Frontend: **15/15 passed**
- CI `47834970799`: PASS, including `rust-windows`
- Release workflow `47835423115`: PASS
- No auto-download or auto-install; the update banner opens a GitHub release URL
- Automatic login: 60 s cooldown, three per profile per hour, 0–30 s jitter
- Probe/retry timers: additive 0–20% jitter
- Windows minimize button added; runtime test still pending

## Conclusion

The pilot is suitable for a small tester group, not a general student release.
Do not claim full Windows, Ubuntu or Fedora support until the pending rows have
real-device evidence. Revisit signing at the 2027-03-31 review or when funding
is available.
