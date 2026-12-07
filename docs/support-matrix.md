# Support matrix

> Honest status, not a marketing claim. A blank or Pending cell is not support.

| Platform / desktop | Install format | Status | Evidence |
|---|---|---|---|
| Omarchy 4.5 / Hyprland | Direct `.pkg.tar.zst` / source PKGBUILD | **Tested (dev build); package published** | Tray, Wi-Fi monitor, keyring, autostart, live login/recovery, UI; package install test pending |
| Arch + GNOME (AppIndicator extension) | AUR | Paused | AUR submission paused until an AUR account is available |
| Arch + GNOME (no extension) | AUR | Paused | AUR submission paused |
| Arch + KDE Plasma | AUR | Paused | AUR submission paused |
| Ubuntu LTS / GNOME | `.deb` | **Container install only** | Package install/remove in Ubuntu 24.04 Docker passed; GUI/tray/login not tested |
| Fedora / GNOME | `.rpm` | **Container install only** | Package install/remove in Fedora Docker passed; GUI/tray/login not tested |
| Windows 11 | NSIS per-user `.exe` | **Owner reports working (v0.2.3)** | Install/widget/login reported working; detailed SmartScreen/tray/keyring evidence still to record |
| Windows 10 22H2 | NSIS per-user `.exe` | Best-effort, untested | Not in the v1 test matrix |

## Provider support

| Provider | Detection | Login success | Invalid credentials | Limits | Expiry |
|---|---|---|---|---|---|
| Sophos / Cyberoam | Verified live | Verified live (`LIVE`) | Verified live (`LOGIN`/`AuthFailed`) | Pending maximum-limit capture | Controlled logout recovery verified; natural expiry pending |

## Signing

- Windows: **unsigned pilot** for the first distribution (limited, labelled,
  checksum-published; review by 2027-03-31). Signing is deferred because there
  is no budget. See `docs/unsigned-pilot.md`.
- Linux packages: repository packages are not GPG-signed yet; SHA-256 checksums
  are published with the artifacts.

## What is not supported

- Firewall bypass, VPN bypass, keepalive tricks, hidden retry loops
- Dynamic/third-party providers
- Auto-update
- Claiming AppImage support; no AppImage is published as supported
- Predicting a release date before the remaining hardware/package tests pass
