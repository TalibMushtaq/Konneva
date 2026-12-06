# Konneva decisions

This is the short working decision log. The full rationale lives in the internal planning document; update this file when a decision changes.

## Confirmed

| Date | Decision | Notes |
|---|---|---|
| 2026-12-06 | **Konneva** is the product name | “Sophos Auto Login” is the v1 capability, not the product name |
| 2026-12-06 | **Sophos** is the first and only v1 provider | Provider architecture stays vendor-neutral for later providers |
| 2026-12-06 | v1 targets **Windows 11 + Linux** | Arch + Omarchy 4 is the primary Linux environment; GNOME/KDE best-effort; Windows 10 22H2 best-effort |
| 2026-12-06 | **Other students will install it** | Signed Windows releases, versioned Linux packages, checksums, install docs and an honest support matrix are release requirements |
| 2026-12-06 | v1 is desktop-only | Android is a later companion app sharing documents, fixtures and conformance scenarios |

## Open

| Decision | Why it matters | Deadline |
|---|---|---|
| Linux v1 distro set: Arch/Omarchy only vs. also Ubuntu/Fedora | Determines whether `.deb`/`.rpm` are v1 or best-effort | Before Phase 7 |
| Windows 10: tested best-effort vs. dropped | Affects support matrix and test hardware | Before Phase 7 |
| Release hosting: GitHub Releases vs. download page vs. AUR combination | Distribution and update instructions | Before Phase 7 |
| Windows signing: Azure Artifact Signing vs. OV certificate vs. unsigned pilot | Other students install it; SmartScreen is a real barrier | Before Phase 7 |
| Signing budget and certificate lead time | Certificate identity paperwork can take days/weeks | Before Phase 7 |
| College acceptable-use policy and permission to distribute | Legal/ethical prerequisite | Before Phase 0 capture / release |
| License: MIT/Apache-2.0 vs. private | Determines whether the repo can be public | Before public release |
| Multi-profile UI in v1 vs. one-profile first-run UI | Scope control | Before Phase 5 |
| One account per network vs. multiple accounts | Data model and UI | Before Phase 5 |
| Notify-only update checker | Post-v1; no auto-updater | Post-v1 |

## Architecture decisions proposed by the plan

These are recommendations, not yet confirmed by the owner:

| Decision | Recommendation | Status |
|---|---|---|
| UI stack | Tauri 2.13 + Rust 2024 + React 19 + TypeScript + Vite | Proposed |
| Linux tray backend | `linux-ksni` (SNI; click events where supported) | Proposed |
| Credential store | `keyring-core` + explicit Windows/Secret Service stores | Proposed |
| Autostart | Small custom module (HKCU Run / XDG `.desktop`) | Proposed |
| Update policy | No auto-update in v1 | Proposed |

## How to record a decision

Add a row with the date, the decision, the reason, and the owner. If a decision reverses an earlier one, keep the old row and add the new one; do not rewrite history.
