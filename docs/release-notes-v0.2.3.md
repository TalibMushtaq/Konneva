# Konneva 0.2.3 — 2026-12-07

## Status: UNSIGNED PILOT

Install from <https://konneva.dartalib.tech> or the assets below. Verify the
SHA-256 before running; expect SmartScreen because the build is unsigned.

## What’s new

- **Notify-only update check**
  - On launch, Konneva reads a small `update.json` version manifest from GitHub.
  - If a newer version exists, it shows an update banner/button that opens the
    release page.
  - It never downloads or installs an update automatically.
- **Windows minimize button** in the widget and dashboard top bar. It minimises
  the window; use the tray icon to bring it back.
- **Fleet-safe login guards**
  - Probe and retry timers get additive 0–20% jitter.
  - Automatic logins get 0–30 s jitter so a fleet does not fire in lockstep.
  - Automatic logins have a 60-second cooldown and a cap of three per profile
    per hour. Manual **Log in now** bypasses the cap.
  - Transient backoff now starts at 60 seconds (then 2, 5, 10 and 15 minutes).
- The normal 300-second recheck still only probes public connectivity endpoints;
  the Sophos login endpoint is contacted only when a portal is detected.
- Wi-Fi scan/setup, 300-second default, saved-password state, settings save
  controls and startup prompt from the previous pilots are included.

## Download

| Artifact | SHA-256 |
|---|---|
| `Konneva_0.2.3_x64-setup.exe` | `8eccd61bc25dde3045b847269279abda5eafaedb858fe5b800b01a0f3b36d484` |
| `Konneva_0.2.3_amd64.deb` | `359f141f3e64b969c1dc5fce91881ee0bd58b1ef2768d87e45e72a2f2135f9c0` |
| `Konneva-0.2.3-1.x86_64.rpm` | `eff73b0d61a2b0a1e92772bc150ded781a1128abfda9fec127858e616ea6ab70` |
| `konneva-0.2.3-1-x86_64.pkg.tar.zst` | `8cb0c983dca887c95b3b34b7b85df199ec282047961cb411f3296081c17c7cdf` |
| `Konneva-0.2.3-android.apk` | `2643091b8754366155299581c2e57917a9c620ba929ada2b42b703d20d9b4f96` |
| `UNSIGNED-PILOT.txt` | `104e33476de3abdb3964bb95f12f824ac196e7f6e1ca9ea7fa292fe4e011e268` |

Windows PowerShell:

```powershell
Get-FileHash .\Konneva_0.2.3_x64-setup.exe -Algorithm SHA256
```

## Install on Omarchy / Arch

The direct package is attached to the release; the AUR is not required.

```bash
# 1. Download konneva-0.2.3-1-x86_64.pkg.tar.zst from this release
# 2. Verify it (optional but recommended)
sha256sum -c --ignore-missing SHA256SUMS.txt

# 3. Install
sudo pacman -U ./konneva-0.2.3-1-x86_64.pkg.tar.zst

# 4. Start the widget
konneva

# Uninstall
sudo pacman -Rns konneva
```

Dependencies come from the official Arch repositories (`webkit2gtk-4.1`,
`gtk3`, `librsvg`, `hicolor-icon-theme`). Enable “Start with system” in Konneva
Settings, or add the app to your Hyprland autostart.

## Android pilot APK

The Android app is sideloaded; it is not on Google Play. It runs as a
foreground service with a compact ongoing notification, checks the configured
Wi-Fi, and sends one login only when the portal asks.

```text
1. Download Konneva-0.2.3-android.apk on the phone.
2. Allow installs from the browser/file manager when prompted.
3. Open Konneva and grant notification + location/nearby-Wi-Fi permissions.
4. Enter the SSID, portal host (default 192.168.150.1), port, username and password.
5. Tap Save, then Start.
6. The ongoing notification shows the current state; tap Log in now to retry manually.
```

Requires Android 8+. The APK is signed with the project’s local pilot key,
not a Play Store key. Keep the signing key if you want to update an installed
copy later.

The app opens on a **Status** tab with a live connection diagram, the current
SSID/IPv4/gateway, and Start/Stop plus **Log in now**. Portal details and the
saved password live on the **Settings** tab, so the status view stays readable.

## Testing the update notice

Install `0.2.3`, then set `update.json` on `main` to a **higher** version (for
example `0.2.4`) or wait for the next release. Relaunch the app; the update
banner should appear. It only opens the release page and does not install.

## Test checklist

1. Verify the installer SHA-256.
2. Install over `0.2.2` or quit the old app first.
3. Connect to the campus Wi-Fi and open setup.
4. Confirm the scan shows the SSID as **Connected**.
5. Confirm the portal host guide is under the portal host field.
6. Save credentials and confirm the **Password saved** state.
7. Check that **Save changes** is visible in Settings.
8. Use the Windows **minimize** button; restore from the tray.
9. Check the login endpoint is not hit when internet is already working.

## Known limitations

- The PowerShell/`netsh` Windows Wi-Fi path still needs this hardware run.
- The update check is best-effort; offline or blocked GitHub access is ignored.
- Ubuntu/Fedora GUI/login and the signed Windows build remain pending.
- No automatic update installation.
