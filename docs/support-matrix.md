# Support matrix

> Honest status, not a marketing claim. A blank or Pending cell is not support.

| Platform / desktop | Install format | Status | Evidence |
|---|---|---|---|
| Omarchy 4.5 / Hyprland | Direct `.pkg.tar.zst` / source PKGBUILD | **Tested; package installed** | Tray, Wi-Fi monitor, keyring, autostart, live login/recovery, UI; direct package install/launch verified |
| Arch + GNOME (AppIndicator extension) | AUR | Paused | AUR submission paused until an AUR account is available |
| Arch + GNOME (no extension) | AUR | Paused | AUR submission paused |
| Arch + KDE Plasma | AUR | Paused | AUR submission paused |
| Ubuntu LTS / GNOME | `.deb` | **Container install only** | Package install/remove in Ubuntu 24.04 Docker passed; GUI/tray/login not tested |
| Fedora / GNOME | `.rpm` | **Container install only** | Package install/remove in Fedora Docker passed; GUI/tray/login not tested |
| Windows 11 | NSIS per-user `.exe` | **Verified (v1.0.0)** | Install, SmartScreen, widget, tray, keyring, autostart, uninstall and login verified on the owner’s machine |
| Windows 10 22H2 | NSIS per-user `.exe` | Best-effort, untested | Not in the v1 test matrix |
| Android 8+ | Sideloaded signed APK | **Pilot built; emulator smoke test** | UI, background service, ongoing notification, SSID band-variant matching and anonymous count setting verified on an Android 17 emulator; real-device portal login pending |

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
