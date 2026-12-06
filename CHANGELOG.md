# Changelog

All notable changes to Konneva are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project intends to follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Internal product/engineering plan and phased implementation checklist (kept out of the public repository).
- Protocol-independent Rust core workspace:
  - `konneva-types`: redacted credentials, profiles, provider config, settings schema, Wi-Fi/probe/HTTP value types.
  - `konneva-provider-api`: `PortalProvider`/`PortalHttp` contracts, typed login results, capabilities and guard rules.
  - `konneva-state`: vendor-neutral reducer, bounded backoff, profile matching and invariant tests.
  - `konneva-redact`: URL/header redaction helpers.
  - `konneva-net`: guarded HTTP client with no redirects, no proxy, host/port/scheme/path pinning, private-IPv4 enforcement for HTTP, source binding, timeouts and a response-size cap.
  - `konneva-vault`: OS keyring integration with explicit Windows/Secret Service stores, read-back verification, self-test, and a memory-only session fallback.
- Rust CI job: format, clippy and workspace tests.
- Guarded-client tests: allowed GET/POST, redirect refusal, public-host refusal, wrong host/port/path, URL userinfo, credential-query refusal, timeout and body cap.
- Vault tests: session round-trip, encode/decode, missing entries, typed error statuses; the OS keyring round-trip passed on Omarchy/Hyprland with GNOME Keyring Secret Service on 2026-12-06.
- Conformance runner and shared scenarios: internet/no login, portal success, invalid credentials, session limit, foreign SSID, transient backoff, user retry and stop/cancel.
- Phase 0 Sophos capture: portal root/client JS read-only, exact `/login.xml` request shape, controlled logout (`LOGIN`) and one fresh login (`LIVE`). Internet restored; no credentials stored; failure/limit/expiry still pending.
- `konneva-provider-sophos`: detection, config validation, one-attempt `/login.xml` request builder and `LIVE`/`LOGIN`/`CHALLENGE` mapping, with contract tests against the captured/sanitized fixtures.
- Linux Wi-Fi monitor: `nmcli` event stream + 15-second poll fallback, SSID/IPv4/gateway/default-route snapshot, foreign-interface-safe parsing and source-address TCP preflight. Live snapshot verified on Omarchy/NetworkManager.
- Branding assets: 1024×1024 Konneva app icon in SVG and PNG.
- Phase 0 discovery scaffolding: capture guide, protocol template, fixture layout, HAR report generator, sanitization helper, secret scan, device-test-log template, stack-decision template and threat-model draft.
- Conformance scenario format, Windows/Linux packaging notes and a Linux `.desktop` template.
- Synthetic Sophos-like fixtures and a local mock portal server for development. These are synthetic and must not be treated as protocol truth.
- Initial CI check for repository secrets and mock-portal syntax.

### Changed

- Confirmed v1 scope: Konneva + Sophos, Windows 11 + Linux, distribution to other students.
- Elevating Windows signing and release distribution to a v1 release requirement.
- Linux v1 support set to Arch/Omarchy 4, Ubuntu LTS and Fedora.
- Release hosting set to GitHub Releases + AUR.
- License set to MIT.
- Code paused pending the real Phase 0 Sophos portal capture.
