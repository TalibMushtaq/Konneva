# Konneva 0.2.0 — 2026-12-07

## Status: UNSIGNED PILOT

This is a testable **unsigned pilot**, not a signed final release. Windows may
show “Windows protected your PC”; verify the SHA-256 and only run a build you
trust. Do not disable SmartScreen.

## What’s new

- The default window is now a compact **392×480 widget** at the bottom-right of
  the work area, above the taskbar.
- It expands into the full **980×720 dashboard** and collapses/hides back to the
  tray.
- New connection card with the status map, network/IP/gateway facts, login
  action, and Networks / Activity / Settings tabs.
- Refreshed app icon and bundled Bricolage Grotesque + Instrument Sans fonts.
- Dashboard re-themed to the same navy/teal palette.
- Hyprland gets a session-only floating/placement rule; other Linux desktops
  open the widget as a normal window.
- Fixed expanded-mode sizing on Hyprland and restored widget mode after a tray
  reveal.

## Download

| Artifact | SHA-256 |
|---|---|
| `Konneva_0.2.0_x64-setup.exe` | `204a4df3350ba15b026c68c990f1a1ee33da59737b48d5efef1f41f61172ea6b` |
| `Konneva_0.2.0_amd64.deb` | `c8eb815e03b74d0ceeae27c312c5c99dc07101f567a87ceaa6d52c6254032b5f` |
| `Konneva-0.2.0-1.x86_64.rpm` | `30796633feed79a6d9cc5c155e691c920757978e1943c4a67719c324b143202c` |
| `UNSIGNED-PILOT.txt` | `104e33476de3abdb3964bb95f12f824ac196e7f6e1ca9ea7fa292fe4e011e268` |

Verify on Windows PowerShell:

```powershell
Get-FileHash .\Konneva_0.2.0_x64-setup.exe -Algorithm SHA256
```

On Linux:

```bash
sha256sum -c SHA256SUMS.txt
```

## Windows 11 test checklist

1. Verify the installer hash above.
2. Run the per-user NSIS installer. It does not require administrator rights.
3. Expect a SmartScreen warning because the build is unsigned.
4. Check that the compact widget opens at the bottom-right, above the taskbar.
5. Test expand → dashboard → collapse → hide → tray reveal.
6. Check the tray menu: Open Dashboard, Reauthenticate, Start/Stop, Settings,
   Help, Quit.
7. Check keyring storage, autostart (HKCU Run), and uninstall.
8. Report results with the Windows build, WebView2 version and any error text.

## Known limitations

- **Windows has not been installed or launched yet.** This release exists to
  run that test.
- Ubuntu/Fedora GUI, tray and portal login are still untested; packages install
  and remove in containers only.
- GNOME/KDE cannot position a Wayland client; the widget opens as a normal
  window there unless a compositor rule is added.
- The Sophos maximum-login-limit and natural session-expiry responses are still
  pending controlled confirmation.
- No auto-update and no telemetry.

## Install / uninstall

See [`docs/install.md`](https://github.com/TalibMushtaq/Konneva/blob/main/docs/install.md)
and [`docs/uninstall.md`](https://github.com/TalibMushtaq/Konneva/blob/main/docs/uninstall.md).

## Signing and replacement

- OV code signing is deferred because there is no budget.
- This pilot is limited to direct-link distribution and must be replaced by
  **2027-03-31** or when signing is available.
- Keep the previous `0.1.0` artifacts for rollback; v1 has no auto-update.

## Rollback

Download and reinstall the previous `v0.1.0` artifact manually. Keep the old
checksums with the old artifact.
