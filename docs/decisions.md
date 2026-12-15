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
| 2026-12-06 | **Phase 0 partial capture + Sophos provider implemented** | `/login.xml` request shape, controlled logout (`LOGIN`), one fresh login (`LIVE`) and the generic invalid-credential response captured; limit/expiry pending; data/usage limit N/A |
| 2026-12-06 | **One controlled logout + fresh login, no stored credentials** | No retry; raw captures kept out of git; username/password not committed |
| 2026-12-06 | **Windows 10 22H2 stays best-effort** | It is not in the primary test matrix; drop it only if it blocks v1 |
| 2026-12-06 | **Multi-profile schema/backend, one-profile first-run UI** | Avoids a later migration without expanding v1 UI scope |
| 2026-12-06 | **One account per network profile** | Multiple accounts are a later addition |
| 2026-12-06 | **Diagnostics view only in v1; CLI post-v1** | Keeps the IPC surface small |
| 2026-12-06 | **Android later; share docs, fixtures and conformance scenarios** | No code sharing in v1 |
| 2026-12-06 | **No auto-updater; a notify-only checker is post-v1** | Smaller attack surface |
| 2026-12-07 | **Windows signing: OV code-signing certificate** | Considered as the replacement path; **deferred because there is no budget**. Not currently funded. |
| 2026-12-07 | **Windows first release: unsigned pilot** | Limited distribution, explicit SmartScreen/HTTP warnings, SHA-256 checksums, no claim of a final signed release; review by **2027-03-31**, replacement depends on future signing funding |
| 2026-12-07 | **Automated login is allowed on the college network** | Project owner confirmed it is allowed and already done in practice; no written policy reference or dedicated test account was provided |
| 2026-12-07 | **Data/usage-limit response is not applicable on the college plan** | Owner confirmed; the portal exposes no data/usage-limit state to capture |
| 2026-12-07 | **Portal host can follow the current private gateway** | The campus hands out different gateways for the same SSID; `useGateway` keeps the profile working while still requiring the SSID match |
| 2026-12-15 | **Credentials are stored unencrypted on device** | Owner feedback: the shared campus password is not secret, and keyring unlock/locked states caused friction. Desktop uses private `credentials.json` and Android private SharedPreferences; legacy keyring entries migrate once and are deleted after read-back |
| 2026-12-15 | **Remove local automatic-login cap/cooldown** | Owner feedback: the three-per-hour/60-second limiter forced manual retries. Automatic logins now wait one random 20–30 s delay; manual login stays immediate; single-flight and permanent-failure lockout remain |
| 2026-12-15 | **Reconnect only to the previous campus OS-saved profile** | Windows/Linux activate an existing saved profile only after an exact SSID scan and fresh live-snapshot check; any other connected Wi-Fi/VPN/unknown SSID disarms recovery. Android cannot force saved-network reconnect and offers Wi-Fi settings instead |

## Open

| Decision | Why it matters | Deadline |
|---|---|---|
| Future signing funding/path (OV, free OSS signing, or another option) | OV is deferred because there is no budget; the unsigned pilot remains limited until a funded signing path exists | Revisit before the 2027-03-31 pilot review |
| Pilot recipient list and distribution channel | The unsigned pilot must stay limited and clearly labelled; do not present it as the final public release | Before publishing the pilot |
| Permission to distribute Konneva to other students | Automated login itself is confirmed allowed; redistribution is a separate policy question | Before release |
| Sophos firmware/template version, if IT can provide it | Helps explain protocol changes over time | Before v1 release |

## Architecture decisions

The shell and D0 evidence now cover most of the original recommendations. The
remaining hardware gate is the Windows WLAN/IP Helper implementation.

| Decision | Recommendation | Status |
|---|---|---|
| UI stack | Tauri 2.13 + Rust 2024 + React 19 + TypeScript + Vite | Implemented; screen-reader/125% checks pending |
| Linux tray backend | `linux-ksni` (SNI; click events where supported) | Implemented and verified on Omarchy/Quickshell |
| Linux Wi-Fi backend | `nmcli` event stream + 15s poll, plus direct NetworkManager D-Bus behind the same trait | Implemented |
| Credential store | Plaintext private file/preferences; legacy `keyring-core` stores used only for one-time migration/cleanup | Implemented and tested; plaintext risk documented |
| Autostart | Small custom module (HKCU Run / XDG `.desktop`) | Implemented; Windows read-back pending hardware |
| Update policy | No auto-update in v1 | Confirmed |
| Single instance | Tauri single-instance plugin | Implemented |

## How to record a decision

Add a row with the date, the decision, the reason, and the owner. If a decision reverses an earlier one, keep the old row and add the new one; do not rewrite history.
