# D0 — Stack decision

**Status: partial.** The Phase 0.4 shell, CSP, Linux Wi-Fi snapshot and keyring
round-trip have evidence on Omarchy; the full 6-check × 4-platform matrix and
the Windows machine are still pending. Do not mark Tauri (or any alternative)
as finally chosen until the remaining cells are filled from real machines.

## Environments

| Environment | Version / details | Tester | Date |
|---|---|---|---|
| Omarchy 4 (Hyprland + Quickshell + NetworkManager) | Omarchy 4.5.0, Hyprland 0.56.2, kernel 7.2.15-1-omarchy, NetworkManager 1.58.1-2 | Talib | 2026-12-06 |
| Arch + GNOME (with AppIndicator extension) | TBD | TBD | TBD |
| Arch + GNOME (without extension) | TBD | TBD | TBD |
| Arch + KDE Plasma | TBD | TBD | TBD |
| Windows 11 | TBD | TBD | TBD |

Record exact versions: Omarchy, Hyprland, Quickshell/omarchy-shell, NetworkManager, GNOME/KDE, Windows build, WebView2, Rust, Tauri.

## Partial evidence (2026-12-06)

| Check | Environment | Result | Evidence |
|---|---|---|---|
| Bare Tauri window and strict CSP | Omarchy 4.5.0 / Wayland | PASS | `tauri dev` opened a mapped, visible window titled `Konneva` (`class: konneva`, `xwayland: false`) under Hyprland 0.56.2; no startup error in the dev log |
| Linux Wi-Fi snapshot | Omarchy / NetworkManager 1.58.1-2 | PASS | `konneva-net` live snapshot test (SSID, IPv4, gateway, default route); direct D-Bus snapshot agrees with `nmcli` |
| Probe client | Omarchy / current Wi-Fi | PASS | Live default probes returned `Internet`; mock tests cover portal/timeout/TLS/refused cases |
| Tauri tray + window | Omarchy 4.5.0 / Hyprland / Quickshell | PASS | `Konneva` window + `org.kde.StatusNotifierItem`; no startup panic |
| Autostart | Omarchy 4.5.0 | PASS | Linux `.desktop` enable/read-back/disable; `--autostart` starts hidden |
| Keyring round-trip | Omarchy / GNOME Keyring Secret Service | PASS | `konneva-vault` live test on 2026-12-06 |
| `libappindicator` runtime dependency | target/debug/konneva | PASS (not loaded) | `ldd` lists GTK/WebKitGTK but not `libappindicator`, despite it remaining a build dependency of the tray stack |
| Windows build toolchain | GitHub `windows-latest` | PASS (compile only) | CI run `47685135273`: `cargo check --workspace` succeeded with MSVC + WebView2 runner prerequisites; no window/WLAN test yet |

The remaining D0 rows (tray, live network transitions, autostart, multi-homed
HTTP, clean exit, GNOME/KDE/Windows) stay blank until the tray and supervisor
exist in Phase 4.

## Checks

Mark each cell **PASS / FAIL / PARTIAL** and link to evidence (screenshot, log, command output). A blank cell is not a pass.

| Check | Omarchy 4 | GNOME + ext | GNOME no ext | KDE | Windows 11 |
|---|---|---|---|---|---|
| Tray icon appears |  |  |  |  |  |
| Tray menu opens and actions work |  |  |  |  |  |
| Tray left-click event (if supported) |  |  |  |  |  |
| Wi-Fi connect/disconnect event arrives |  |  |  |  |  |
| SSID / IPv4 / gateway query correct |  |  |  |  |  |
| Keyring write/read/delete round-trip |  |  |  |  |  |
| Locked/missing keyring handled |  |  |  |  |  |
| Autostart launches after login |  |  |  |  |  |
| Mock portal reached over Wi-Fi with Ethernet up |  |  |  |  |  |
| Exit leaves no orphan process |  |  |  |  |  |

## Observations

### Omarchy 4

- Tray:
- Wi-Fi events:
- Keyring:
- Autostart:
- Multi-homed HTTP:
- Shutdown:
- Notes:

### Arch + GNOME

- With extension:
- Without extension:
- Notes:

### Arch + KDE

- Tray:
- Notes:

### Windows 11

- Tray:
- WLAN ACM events:
- Credential Manager:
- HKCU Run:
- Multi-homed HTTP:
- Callback storm/shutdown:
- Notes:

## Runtime dependency check

- Does the Tauri build still link or load libappindicator when `linux-ksni` is enabled? (`ldd`, `strace`, runtime test)
- Result:
- If yes, is the dependency declared in the package?
- WebView2 version on Windows:
- WebKitGTK version on Linux:

## Decision

- Chosen stack: **TBD**
- Reason:
- Fallback considered: **Python 3.12 + PySide6**
- Fallback trigger:
- Date:
- Owner:

## Follow-up actions

- [ ] File any workarounds in `docs/decisions.md`.
- [ ] Update `docs/decisions.md` and the internal planning docs if the stack changes.
- [ ] Attach evidence under `docs/evidence/d0/` (create it when there is something to store).
