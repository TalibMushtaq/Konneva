# D0 — Stack decision

**Status: not run.** This file is the evidence template for the two-day feasibility spike. Do not mark Tauri (or any alternative) as chosen until this table is filled from real machines.

## Environments

| Environment | Version / details | Tester | Date |
|---|---|---|---|
| Omarchy 4 (Hyprland + Quickshell + NetworkManager) | TBD | TBD | TBD |
| Arch + GNOME (with AppIndicator extension) | TBD | TBD | TBD |
| Arch + GNOME (without extension) | TBD | TBD | TBD |
| Arch + KDE Plasma | TBD | TBD | TBD |
| Windows 11 | TBD | TBD | TBD |

Record exact versions: Omarchy, Hyprland, Quickshell/omarchy-shell, NetworkManager, GNOME/KDE, Windows build, WebView2, Rust, Tauri.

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
