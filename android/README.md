# Konneva Android

A small Kotlin app that monitors the configured campus Wi-Fi, signs in to the
Sophos captive portal when needed, and stays in the background as a foreground
service with an ongoing notification.

- Min SDK: Android 8 (26)
- Target/compile SDK: 36
- Package: `dev.konneva.android`
- Version: `1.1.0`
- Author: Talib Mushtaq

## Build

Prerequisites: JDK 17, Android SDK 36, and the SDK build tools. `local.properties`
must point at the SDK (it is intentionally ignored).

```bash
cd android
./gradlew :app:assembleDebug
# or a minified release build:
./gradlew :app:assembleRelease
```

Debug APK:

```text
app/build/outputs/apk/debug/app-debug.apk
```

Release APK (unsigned until signed):

```text
app/build/outputs/apk/release/app-release-unsigned.apk
```

The published pilot APK is signed with a local pilot key kept outside this repository. Android 10+ users should set Location to “Allow all the time” for background SSID checks.
Back up that key before publishing future updates; Android will not install an
update signed with a different key over an existing install.

## Install

With a connected phone:

```bash
adb install -r app/build/outputs/apk/release/Konneva-1.1.0-android.apk
```

Or transfer the APK, allow installs from the browser/file manager, and open it.

## How it runs

- A foreground service (`KonnevaService`) owns monitoring.
- The app opens on a **Status** tab: an animated diagram, the current
  SSID/IPv4/gateway, the resolved portal address, Start/Stop and **Log in now**.
  Wi-Fi and login fields are on the **Settings** tab.
- A compact ongoing notification shows the state and has **Log in now** and
  **Open** actions.
- A `ConnectivityManager` callback triggers an immediate check; a five-minute
  fallback checks again. Event checks are throttled to one per minute.
- The service starts after reboot only if both “Start after reboot” and
  “Monitoring” were enabled.
- One login is in flight at a time. Automatic logins wait one random 20–30
  seconds (interrupted by **Log in now**); there is no hourly cap or cooldown.
  A rejected password, session limit or blocked account still pauses automatic
  login after reconnecting to the same campus Wi-Fi or switching bands.
- The Settings tab has **Use current Wi-Fi** to fill the Wi-Fi name (SSID) and
  show current IPv4/gateway details. It never overwrites a typed name on failure.
- No polling on cellular data and no wake locks.

Android may still kill background work on aggressive OEM battery managers. If
that happens, exempt Konneva from battery optimization in system settings.

## Permissions

- `POST_NOTIFICATIONS` for the ongoing notification (Android 13+)
- `ACCESS_FINE_LOCATION` / `ACCESS_COARSE_LOCATION` and `NEARBY_WIFI_DEVICES`
  to read the current SSID
- `FOREGROUND_SERVICE` / `FOREGROUND_SERVICE_SPECIAL_USE` for the monitor
- `RECEIVE_BOOT_COMPLETED` for optional reboot start

## Security notes

- The portal is HTTP. Credentials are only sent to a private IPv4 host, but they
  are not encrypted on the local network; the UI states this explicitly.
- The shared campus password is stored as **plain text** in private
  SharedPreferences so it does not depend on AndroidKeyStore. Older encrypted
  preferences are migrated and removed after read-back; backups are disabled.
  Use the **Open Wi-Fi settings** button when Android needs you to rejoin Wi-Fi:
  Android 10+ does not allow a normal app to force a saved-network reconnect.
- The app never logs the password or cookies.
- The optional presence heartbeat sends a random install ID, platform and version to
  `https://konneva.vercel.app/api/presence` (falling back to the custom domain); it never includes the SSID, portal or
  credentials and can be disabled in Settings.
- SSID matching accepts band variants such as “Alvas WiFi 5G (T)” and updates the
  saved name automatically on the next check.
- It does not join Wi-Fi networks itself; join the network in Android settings.
  Desktop builds add guarded reconnection to a previously connected campus
  OS-saved profile, but Android keeps monitoring-only behavior.
- This is a sideloaded pilot, not a Play Store release.
