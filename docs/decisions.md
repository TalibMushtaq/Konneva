# Konneva decisions

This is the short working decision log. The full rationale lives in the internal planning document; update this file when a decision changes.

## Confirmed

| Date | Decision | Notes |
|---|---|---|
| 2026-12-06 | **Konneva** is the product name | “Sophos Auto Login” is the v1 capability, not the product name |
| 2026-12-06 | **Sophos** is the first and only v1 provider | Provider architecture stays vendor-neutral for later providers |
| 2026-12-06 | v1 targets **Windows 11 + Linux** | Windows 11 primary; Windows 10 22H2 best-effort |
| 2026-12-06 | Linux v1 support: **Arch/Omarchy 4 + Ubuntu LTS + Fedora** | GNOME/KDE are the desktop environments to test on those distros; KDE stays best-effort |
| 2026-12-06 | **Other students will install it** | Signed Windows releases, versioned Linux packages, checksums, install docs and an honest support matrix are release requirements |
| 2026-12-06 | **License: MIT** | Public repository is MIT-licensed |
| 2026-12-06 | **Release hosting: GitHub Releases + AUR** | Windows installer, Linux packages, checksums and release notes on GitHub; Arch package on the AUR |
| 2026-12-06 | v1 is desktop-only | Android is a later companion app sharing documents, fixtures and conformance scenarios |
| 2026-12-06 | **Phase 0 partial capture + Sophos provider implemented** | `/login.xml` request shape, controlled logout (`LOGIN`) and one fresh login (`LIVE`) captured; failure/limit/expiry tests still pending |
| 2026-12-06 | **One controlled logout + fresh login, no stored credentials** | No retry; raw captures kept out of git; username/password not committed |

## Open

| Decision | Why it matters | Deadline |
|---|---|---|
| Windows signing: Azure Artifact Signing vs. OV certificate vs. unsigned pilot | Other students install it; SmartScreen is a real barrier | Before Phase 7 |
| Signing budget and certificate lead time | Certificate identity paperwork can take days/weeks | Before Phase 7 |
| Windows 10: tested best-effort vs. dropped | Affects support matrix and test hardware | Before Phase 7 |
| College acceptable-use policy and permission to distribute | Legal/ethical prerequisite | Before Phase 0 capture / release |
| Multi-profile UI in v1 vs. one-profile first-run UI | Scope control | Before Phase 5 |
| One account per network vs. multiple accounts | Data model and UI | Before Phase 5 |
| Notify-only update checker | Post-v1; no auto-updater | Post-v1 |

## Architecture decisions proposed by the plan

These are recommendations, not yet confirmed by the owner. The D0 spike still decides whether Tauri proceeds as planned.

| Decision | Recommendation | Status |
|---|---|---|
| UI stack | Tauri 2.13 + Rust 2024 + React 19 + TypeScript + Vite | Proposed |
| Linux tray backend | `linux-ksni` (SNI; click events where supported) | Proposed |
| Linux Wi-Fi backend | Initial `nmcli` event stream + 15s poll; direct NetworkManager D-Bus later behind the same trait | Implemented initial |
| Credential store | `keyring-core` + explicit Windows/Secret Service stores | Implemented, pending D0/desktop matrix |
| Autostart | Small custom module (HKCU Run / XDG `.desktop`) | Proposed |
| Update policy | No auto-update in v1 | Proposed |

## How to record a decision

Add a row with the date, the decision, the reason, and the owner. If a decision reverses an earlier one, keep the old row and add the new one; do not rewrite history.
