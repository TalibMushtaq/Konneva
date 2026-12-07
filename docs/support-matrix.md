# Support matrix

> Honest status, not a marketing claim. A blank or Pending cell is not support.

| Platform / desktop | Install format | Status | Evidence |
|---|---|---|---|
| Omarchy 4.5 / Hyprland | AUR/source PKGBUILD | **Tested (dev build)** | Tray, Wi-Fi monitor, keyring, autostart, live login/recovery, UI |
| Arch + GNOME (AppIndicator extension) | AUR | Pending | Not tested |
| Arch + GNOME (no extension) | AUR | Pending | Tray-unavailable fallback needs a real run |
| Arch + KDE Plasma | AUR | Pending | Not tested |
| Ubuntu LTS / GNOME | `.deb` | **Container install only** | Package install/remove in Ubuntu 24.04 Docker passed; GUI/tray/login not tested |
| Fedora / GNOME | `.rpm` | **Container install only** | Package install/remove in Fedora Docker passed; GUI/tray/login not tested |
| Windows 11 | NSIS per-user `.exe` | **Pilot artifact published; not installed** | Unsigned NSIS built and published; SmartScreen/tray/WLAN/install tests pending |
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
