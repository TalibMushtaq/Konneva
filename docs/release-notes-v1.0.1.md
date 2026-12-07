# Konneva 1.0.1 — 2026-12-08

## Login retry fix

Konneva now waits a few seconds after Wi-Fi association and retries temporary
portal failures automatically instead of asking you to sign in. A freshly
associated portal often answers the first request before its session is ready;
1.0.1 absorbs that race.

- Waits ~4 seconds after association before the first automatic login.
- Retries transient login failures after 5 s, 10 s and 20 s.
- Retries an unreadable portal response twice, then stops rather than looping.
- Keeps the three-automatic-logins-per-hour cap and the one-login-at-a-time
  guard, so the portal is never hammered.
- A rejected password, session limit or blocked account still pauses automatic
  login immediately; Konneva never retries a wrong password.
- The presence heartbeat now falls back to `konneva.dartalib.tech` if
  `konneva.vercel.app` is unavailable.

The Windows installer is **unsigned**, so SmartScreen warns on first run.
The Android APK is a sideloaded pilot. Verify `SHA256SUMS.txt` before running.

## What’s included from 1.0.0

- Windows 11, Omarchy/Arch and Android downloads with per-OS guides.
- Android Status/Settings screens, foreground service and ongoing notification.
- Adaptive SSID band variants (“Alvas WiFi” ↔ “Alvas WiFi 5G (T)”).
- Anonymous active/device counts with an opt-out in Settings.
- Version and “by Talib Mushtaq” in the app.

## Download

| Platform | Asset |
|---|---|
| Windows 11 (x64, per-user) | `Konneva_1.0.1_x64-setup.exe` |
| Omarchy 4 / Arch (x86_64) | `konneva-1.0.1-1-x86_64.pkg.tar.zst` |
| Android 8+ (sideload) | `Konneva-1.0.1-android.apk` |
| Ubuntu / Fedora (paused) | `Konneva_1.0.1_amd64.deb`, `Konneva-1.0.1-1.x86_64.rpm` |

`SHA256SUMS.txt` covers every asset.

## Install

### Windows 11

1. Download the `.exe` and the matching `SHA256SUMS.txt`.
2. Verify the hash, then run the installer. It is per-user and needs no admin.
3. If SmartScreen appears, choose **More info → Run anyway** only after the hash
   matches.
4. Connect to campus Wi-Fi, save the login once, and enable **Start at login** if
   wanted.

### Omarchy 4 / Arch

```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
sudo pacman -U ./konneva-1.0.1-1-x86_64.pkg.tar.zst
konneva
```

### Android

1. Download the APK on the phone and allow installs from the browser.
2. Grant notification, location and nearby-Wi-Fi permissions; set Location to
   **Allow all the time** on Android 10+.
3. Enter the SSID, portal details and login, save, then start.

## Privacy

Presence sends only a random install ID, platform and version; it never includes
credentials, SSID or portal data. Disable **Share anonymous usage count** in
Settings to stop it. Login credentials stay in the OS keyring or AndroidKeyStore.

## Known limitations

- Windows installer remains unsigned; SmartScreen warns.
- Android needs a physical-device portal login; emulator tests cover the UI,
  service, notification and SSID variants, while reducer tests cover the retry
  schedule.
- Ubuntu/Fedora desktop testing and the AUR submission remain paused.
- Live counts appear after the Vercel project has a KV/Upstash store.
