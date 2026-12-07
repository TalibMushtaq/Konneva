# Konneva 0.2.1 — 2026-12-07

## Status: UNSIGNED PILOT

This is a testable **unsigned pilot**, not a signed final release. Windows may
show “Windows protected your PC”; verify the SHA-256 and only run a build you
trust. Do not disable SmartScreen.

## What’s new

- **Windows Wi-Fi monitoring** now works instead of showing the Linux
  `NetworkManager/nmcli` warning. It reads the active Wi-Fi adapter, SSID, IPv4
  address, gateway, default route and VPN adapters.
- **Guided Wi-Fi setup** scans nearby networks, lets you pick the one you want,
  and requires you to confirm the PC is connected to that SSID before continuing.
- The setup defaults the portal host to **`192.168.150.1`** and includes a
  browser-address-bar guide showing exactly which part is the portal host.
- New profiles and settings use a **300-second** recheck interval. Existing
  configurations that still use the old 60-second default are migrated.
- Credentials now show a clear **“Password saved”** state with the stored
  username and keyring backend. The password itself is never displayed.
- Settings has a visible **Save changes** button at the top and a sticky save
  bar at the bottom.
- After setup, the dashboard asks whether to **start Konneva at login**.
- The setup test-login step and start-at-login choice now persist together.

## Download

| Artifact | SHA-256 |
|---|---|
| `Konneva_0.2.1_x64-setup.exe` | `6a93838b8f36f0ec1dd4e7a170f9afae1314a564795531cadc960edbdb0a0c43` |
| `Konneva_0.2.1_amd64.deb` | `f4a387ac449c053c41851a54498fe2c33b287ca40136c6bdb49819aba8243568` |
| `Konneva-0.2.1-1.x86_64.rpm` | `f97a52582ca354d5e6e77da8a701e1c60ae804736edd532494e5d14130787379` |
| `UNSIGNED-PILOT.txt` | `104e33476de3abdb3964bb95f12f824ac196e7f6e1ca9ea7fa292fe4e011e268` |

Windows PowerShell:

```powershell
Get-FileHash .\Konneva_0.2.1_x64-setup.exe -Algorithm SHA256
```

Linux:

```bash
sha256sum -c SHA256SUMS.txt
```

## Windows 11 test checklist

1. Verify the installer SHA-256 against `SHA256SUMS.txt`.
2. Run the per-user NSIS installer. It does not require administrator rights.
3. Expect a SmartScreen warning because the build is unsigned.
4. Confirm the widget opens at the bottom-right, above the taskbar.
5. Open setup, scan Wi-Fi, select your campus SSID, and use **Check connection**.
6. Confirm the portal host defaults to `192.168.150.1`; keep “current gateway”
   enabled unless your campus uses a fixed host.
7. Save credentials; confirm the **Password saved** state appears.
8. Save settings from the top button or the sticky bar.
9. Enable “start at login” from the prompt or the setup step.
10. Report any error text, Windows build and WebView2 version.

## Known limitations

- **Windows runtime is still new.** This release is specifically for the
  hardware test; the PowerShell/netadapter and `netsh` paths compile but have
  not run on a physical Windows 11 machine yet.
- Wi-Fi monitoring on Windows polls every 15 seconds; joining a network may take
  a moment to appear.
- Ubuntu/Fedora GUI, tray and portal login remain untested on real machines.
- GNOME/KDE cannot position a Wayland client; the widget opens as a normal
  window there.
- The Sophos maximum-login-limit and natural session-expiry responses still
  need controlled confirmation.
- No auto-update and no telemetry.

## Install / uninstall

See [`docs/install.md`](https://github.com/TalibMushtaq/Konneva/blob/main/docs/install.md)
and [`docs/uninstall.md`](https://github.com/TalibMushtaq/Konneva/blob/main/docs/uninstall.md).

## Signing and replacement

- OV code signing is deferred because there is no budget.
- This pilot is limited to direct-link distribution and must be replaced by
  **2027-03-31** or when signing is available.
- Keep `v0.2.0` artifacts for rollback; v1 has no auto-update.

## Rollback

Download and reinstall the previous `v0.2.0` artifact manually. Keep the old
checksums with the old artifact.
