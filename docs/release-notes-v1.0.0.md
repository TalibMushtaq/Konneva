# Konneva 1.0.0 — 2026-12-08

## First public release

Konneva keeps Sophos captive-portal Wi-Fi signed in on Windows 11,
Omarchy/Arch and Android. Download from <https://konneva.dartalib.tech> or the
assets below.

The Windows installer is **unsigned**, so SmartScreen warns on first run.
Verify `SHA256SUMS.txt` before running. The Android build is a sideloaded pilot,
not a Play Store release.

## What’s new

- **Live usage on the website** — the home page shows devices active in the last
  twelve minutes and the total number of devices counted. A random install ID
  sends an anonymous heartbeat only while connected; no credentials, SSID,
  portal address or browsing data is included. Disable it in Settings.
- **Campus SSID variants adapt automatically** — “Alvas WiFi” now matches
  “Alvas WiFi 5G (T)” (and similar band/parenthetical suffixes) on desktop and
  Android, and the saved name updates to the network in use.
- **Android Status and Settings screens** — a live connection diagram, current
  SSID/IPv4/gateway/portal, a saved-password hint and notification actions.
- **Per-OS website guides** — Windows, Omarchy/Arch and Android each have their
  own download page with checksums and step-by-step setup.
- **Version and author** — the app now shows `v1.0.0` and “by Talib Mushtaq”.
- Fleet-safe login guards, the 300-second recheck, notify-only update check and
  Wi-Fi setup flow from the 0.2.x pilots are included.

## Download

| Platform | Asset |
|---|---|
| Windows 11 (x64, per-user) | `Konneva_1.0.0_x64-setup.exe` |
| Omarchy 4 / Arch (x86_64) | `konneva-1.0.0-1-x86_64.pkg.tar.zst` |
| Android 8+ (sideload) | `Konneva-1.0.0-android.apk` |
| Ubuntu / Fedora (paused) | `Konneva_1.0.0_amd64.deb`, `Konneva-1.0.0-1.x86_64.rpm` |

`SHA256SUMS.txt` covers every asset. Windows verification:

```powershell
Get-FileHash .\Konneva_1.0.0_x64-setup.exe -Algorithm SHA256
```

## Install

### Windows 11

1. Download the `.exe` and the matching `SHA256SUMS.txt`.
2. Verify the hash, then run the installer. It is per-user and needs no admin.
3. If SmartScreen appears, choose **More info → Run anyway** only after the hash
   matches.
4. Connect to campus Wi-Fi, save the login once, and enable **Start at login** if
   wanted.

Uninstall from **Settings → Apps → Konneva**; turn off **Start at login** inside
Konneva first.

### Omarchy 4 / Arch

```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
sudo pacman -U ./konneva-1.0.0-1-x86_64.pkg.tar.zst
konneva
```

Enable **Start with system** in Konneva Settings. Uninstall with
`sudo pacman -Rns konneva`.

### Android

1. Download the APK on the phone and allow installs from the browser.
2. Grant notification, location and nearby-Wi-Fi permissions. On Android 10+ set
   Location to **Allow all the time**.
3. Enter the SSID, portal host, port, username and password; save and start.
4. The ongoing notification shows the state and offers **Log in now** / **Open**.

## Privacy

The only non-portal network requests are the notify-only update check and the
optional presence heartbeat. Presence sends a random install ID, platform and
version to `https://konneva.vercel.app/api/presence` (falling back to the custom domain); the server hashes the ID
and does not store IP addresses. Turn off **Share anonymous usage count** in
Settings to stop it. Login credentials are stored in the OS keyring (desktop) or
AndroidKeyStore (Android).

## Known limitations

- The Windows installer is not code-signed; SmartScreen warns.
- Android still needs a physical-device portal login; the emulator smoke test
  covers the UI, service, notification, SSID variants and the count toggle.
- Ubuntu/Fedora desktop GUI testing and the AUR submission are paused.
- The manual screen-reader pass is still pending.
- Live counts appear after the Vercel project has a KV/Upstash store.
