# Changelog

All notable changes to Konneva are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project intends to follow [Semantic Versioning](https://semver.org/).

## [1.1.0] - 2026-12-15
**What changed:** Removed the desktop `LoginLimiter` (60-second cooldown/three-per-hour cap) and the Android `allowAutomaticLogin` counter; automatic logins now wait one random 20–30 seconds, while manual “Log in now” stays immediate and single-flight. Added a fresh `current_wifi` Tauri command plus **Wi-Fi name (SSID)** labels and **Use current Wi-Fi** buttons in desktop setup/profiles and Android settings, showing IPv4/gateway/interface details without overwriting input on failure. Added `PlaintextFileVault` (`credentials.json`, atomic read-back, Unix `0700`/`0600`), one-time desktop keyring migration, Android SharedPreferences plaintext migration, and updated clear-credentials/UI copy. Added desktop `reconnect_saved_network`, `ReconnectPolicy`, NetworkManager UUID activation and Windows WLAN profile activation with exact-SSID scans and fresh live-snapshot guards; foreign/unknown/VPN networks disarm recovery. Updated docs, website copy, threat model, tests and Android Wi-Fi-settings fallback.
**Why:** Users were forced to log in manually when the hourly cap/cooldown triggered; some did not understand what SSID meant; keyring locks added friction for a shared campus password; and campus Wi-Fi dropouts needed automatic recovery without overriding another user-selected Wi-Fi.
**Impact:** Desktop and Android credential storage is intentionally unencrypted locally; password remains write-only and redacted. Automatic retries are no longer locally capped, though rejected credentials/session limits/blocked accounts still pause automatic login. Desktop reconnect activates only an existing OS-saved profile; Android 10+ cannot force saved-network reconnect and instead offers **Open Wi-Fi settings**. Rust tests (154 passed, 10 ignored), clippy, UI tests (18 passed), UI build and Android debug APK build pass.
**Verification fixes:** Recheck live Wi-Fi after saved-profile lookup, protect in-progress setup edits from delayed Wi-Fi results, replace credential files atomically on Windows, prevent cleared credentials from being imported again, and preserve the Android login pause across same-campus reconnects.
**Follow-ups:** Verify reconnect and the current-Wi-Fi button on real Omarchy and Windows 11 hardware, and confirm migration with an existing OS keyring and on a physical Android device.

## [2026-12-08] - Enable live active-user counts
**What changed:** Provisioned the free `konneva-presence` Upstash for Redis store in `iad1` through the Vercel Marketplace and connected it to the `konneva` project's Production environment as `KV_REST_API_URL`/`KV_REST_API_TOKEN`. Added a random `KONNEVA_STATS_PEPPER` secret, and let `vercel link` add `.vercel` and `.env*` to `website/.gitignore`.
**Why:** `https://konneva.vercel.app/api/stats` returned `configured:false`, so the landing page hid the active and total device counters even though both clients already send the anonymous 5-minute heartbeat.
**Impact:** Production `/api/stats` can now read the store and the site shows the live counts. No client or UI code changed; heartbeats remain opt-out and store only a peppered hash of the random install ID.
**Follow-ups:** Confirm the first real desktop and Android heartbeats land, and watch the Upstash free-tier command limit.

## [2026-12-08] - Fix Omarchy package loading the dev server
**What changed:** Changed `packaging/linux/PKGBUILD` to build with `ui/node_modules/.bin/tauri build --no-bundle` from `src-tauri` instead of `cargo build --release`. Added a comment explaining that only the Tauri CLI enables the `custom-protocol` feature that embeds `ui/dist` in the binary, and ignored the `packaging/linux/konneva/` VCS mirror that `makepkg` leaves in the PKGBUILD directory.
**Why:** The owner's locally built Omarchy package showed "Could not connect to localhost: Connection refused" after every reboot. A plain `cargo build --release` compiles Tauri in dev mode, so the installed app loaded `http://localhost:1420` and failed because no Vite dev server runs outside `tauri dev`. The checked-in `konneva-1.0.0-1-x86_64.pkg.tar.zst` has the same defect.
**Impact:** Rebuilt packages now launch the bundled UI offline. Existing local builds must be rebuilt and reinstalled; release `.deb`, `.rpm` and Windows artifacts built by CI are unaffected because they already use the Tauri CLI.
**Follow-ups:** Republish the Omarchy package for v1.0.1 and regenerate its checksum; the installed `konneva 0.2.3-1` on the owner's laptop is stale and still points at the dev server.

## [2026-12-08] - Konneva v1.0.1 login retries
**What changed:** Added a 4-second settle delay after Wi-Fi association and rapid retries for transient and unreadable portal responses (5/10/20 seconds, then normal backoff). The desktop reducer now marks retry attempts, the supervisor bypasses only the 60-second cooldown for those retries while keeping the three-per-hour cap, and the widget/dashboard no longer label a retry as “Login rejected”. Android mirrors the settle delay, 5-second retries, two unreadable-response retries, and the retry status. The presence heartbeat now tries `konneva.vercel.app` and falls back to `konneva.dartalib.tech`.
**Why:** The owner reported that a freshly connected portal immediately prompted for login instead of recovering on its own; a few seconds of readiness and automatic retries preserve the point of the app.
**Impact:** Incorrect credentials, session limits and blocked accounts still pause immediately. Retries remain one-at-a-time and capped at three automatic logins per hour. Version is now 1.0.1 on desktop, Android, website and package.
**Follow-ups:** Verify the retry timing against the live college portal and record a physical Android login.

## [2026-12-08] - Konneva v1.0.0
**What changed:** Bumped the desktop, UI, Android, Omarchy package, website fallback and update manifest to `1.0.0`; Android version code is now `3`, and the portal request user agent reports `1.0.0`. Published the v1.0.0 release with Windows, Omarchy/Arch, Android and checksum assets and refreshed the README, install guide, support matrix, device/testing logs and release notes.
**Why:** The owner asked for the first official public version after the Windows, Omarchy and Android builds were working.
**Impact:** v1.0.0 is the current download on the website and GitHub. The Windows installer remains unsigned and still triggers SmartScreen; the Android APK remains a sideloaded pilot signed with the local pilot key.
**Follow-ups:** Record a physical Android portal login, complete the screen-reader pass, and sign the Windows build when a certificate is available.

## [2026-12-08] - Anonymous active-user count
**What changed:** Added `website/app/api/presence/route.ts`, `website/app/api/stats/route.ts`, `website/lib/stats.ts` and `website/components/LiveStats.tsx`; the home page shows active devices and total counted devices. Added an Upstash-compatible Redis client (KV/Upstash environment names), hashed install IDs, a 12-minute active window, a hashed per-IP rate limit and a hidden fallback when storage is absent. Added a random install ID and 5-minute heartbeat to the desktop supervisor and Android foreground service, with a **Share anonymous usage count** toggle in both Settings screens and updated privacy copy. Both clients try `konneva.vercel.app` first and fall back to `konneva.dartalib.tech` if that alias is unreachable.
**Why:** The owner wants a public live user counter on `konneva.vercel.app` without exposing credentials, SSIDs or portal data.
**Impact:** Presence is on by default and opt-out. The heartbeat sends only a random install ID, platform and version; the server hashes the ID and never stores IP addresses. Live numbers stay hidden until the Vercel project has a KV/Upstash store.
**Follow-ups:** Attach the free Upstash Redis integration in Vercel and set `KONNEVA_STATS_PEPPER`; verify counts from a physical device.

## [2026-12-08] - Automatic campus SSID variants and app attribution
**What changed:** Added `ssid_matches` in `konneva-types`, used it for profile matching, and emit/persist the current band variant when it matches. Mirrored the logic in `android/.../KonnevaService.kt`, `ui/src/lib/ssid.ts` and the setup wizard. Added the author line under the version in the desktop Settings/About block and the Android header. The Android status/settings tabs, connection diagram, saved-password hint and full-screen insets from the earlier UI pass are included in this release.
**Why:** The owner switches between SSIDs such as “Alvas WiFi” and “Alvas WiFi 5G (T)” and had to edit the profile each time; the app also needed visible attribution.
**Impact:** Exact profiles still work, but band-suffixed variants now match without editing and the saved SSID updates on the next check. A genuinely different network still shows “Different network”.
**Follow-ups:** Confirm the auto-adopt path on the owner’s physical Android device and on a second Windows network.

## [2026-12-07] - Website platform picker and per-OS install guides
**What changed:** Replaced the single mixed installer panel with three download cards (Windows, Linux, Android) and a three-step quick start at the top of the landing page. Added `/windows`, `/linux` and `/android` guide routes, each with a direct asset link, file name/size, copyable SHA-256, numbered install steps, permissions and uninstall notes. Added `lib/use-release.ts`, `SiteHeader`, `SiteFooter`, `PlatformDownloads`, `GuideDownload`, `Checksum`, `PlatformSwitch` and shared inline icons; removed the obsolete `components/DownloadCard.tsx`; updated metadata, footer copy, responsive CSS and the website README.
**Why:** The owner asked for a user-friendly download flow: one installer per OS, each on its own page with all install steps, and APK/Windows/Linux choices plus a run guide at the top of the home page.
**Impact:** Static routes `/windows`, `/linux` and `/android`. The GitHub release lookup still runs client-side, so a new release updates every card and guide without a redeploy. No backend, API routes or new dependencies. Long shell commands wrap on phones to avoid horizontal overflow.
**Follow-ups:** Verify the three new routes on the live Vercel deployment after CI.

## [2026-12-07] - Android status/settings split and connection diagram
**What changed:** Split the Android screen into **Status** and **Settings** tabs. Status shows an animated This PC → Wi-Fi → Firewall → Internet diagram, the live SSID/IPv4/gateway/portal values, Start/Stop and **Log in now**; the form moved to Settings with a saved-password hint. Applied system-bar and cutout insets so the header no longer runs under the status bar, bumped the APK version code to 2, and rebuilt/signed the pilot APK.
**Why:** The single long form hid the current state, gave no feedback while checking, and overlapped the system bars. The owner asked for the desktop-style feedback and a real status view.
**Impact:** Same background behavior and permissions; only the UI layout changed. The release asset checksum changed and the site picks up the new asset automatically.
**Follow-ups:** Verify the new layout on a physical phone and confirm the diagram in busy/error states against the real portal.

## [2026-12-07] - Android Kotlin pilot and completed Windows checklist
**What changed:** Added `android/`, a Kotlin Android 8+ app using a foreground service, network callback, five-minute fallback checks, an ongoing notification with **Log in now** / **Open** actions, AndroidKeyStore-encrypted credentials, and the same one-login/cooldown/hourly-cap guards as desktop. Built and signed a minified release APK and attached `Konneva-0.2.3-android.apk` to the release, with direct download/install instructions on the website. Updated the website to show the Android card and README/support/device logs. Marked the Windows 11 checklist (install, SmartScreen, tray, keyring, autostart, uninstall, login) complete based on the owner’s hardware run.
**Why:** The owner asked for an efficient Android version that lives in the background with a small notification-bar widget, and confirmed the Windows checklist is working.
**Impact:** Android users can sideload the pilot APK; it is not on Google Play and is signed with a local pilot key. The emulator smoke test verified UI, service, Wi-Fi state and notification actions; a real-device portal login is still pending.
**Follow-ups:** Test the APK on a physical phone, verify reboot/background behavior and uninstall, back up the Android pilot signing key, and publish a proper Play Store build only after signing/release decisions.

## [2026-12-07] - Direct Omarchy package
**What changed:** Built `konneva-0.2.3-1-x86_64.pkg.tar.zst` with `makepkg` and attached it to the `v0.2.3` GitHub release, updating `SHA256SUMS.txt` and the release notes. Fixed the PKGBUILD for modern Arch: `libayatana-appindicator` instead of the unavailable `libappindicator-gtk3`, and disabled LTO/debug packaging to avoid the `aws-lc-sys` link failure and debug package. Added a direct Omarchy/Arch card with install/uninstall commands to the website and updated the README/support matrix/device log.
**Why:** The owner wants Omarchy users to install directly from the release/website without waiting for AUR registration.
**Impact:** Omarchy/Arch users can run `sudo pacman -U ./konneva-0.2.3-1-x86_64.pkg.tar.zst`. The package was installed and launched on the owner’s Omarchy machine. It is unsigned; checksums are published. Other Linux desktop support and AUR submission remain paused.
**Follow-ups:** Record a real `pacman -U` install/launch/uninstall test on Omarchy; keep the website’s Vercel Output Directory at the default `.next`.

## [2026-12-07] - Static download website
**What changed:** Added `website/`, a static Next.js 16 landing/download site with the Konneva brand/icon/fonts, a compact product preview, and a direct Windows installer card. The page fetches the newest published GitHub release in the browser (including pre-releases), shows the version/date/size/SHA-256 and direct asset URL, and falls back to `update.json` and a bundled version if GitHub is unavailable. The page is prerendered and has no API routes, database or environment variables. Updated the README/support matrix/device log to record the owner’s working Windows 11 run and pause Linux desktop/AUR work for now.
**Why:** The owner wants users to install directly from a clean website instead of navigating GitHub, while avoiding a backend.
**Impact:** The site is deployed at https://konneva.dartalib.tech and automatically follows new GitHub releases; no redeploy is needed. It shows the Windows installer and the direct Omarchy/Arch package while other Linux desktop support is paused.
**Follow-ups:** Deploy on Vercel, point the preferred domain at it, and verify the live page picks up the next release.

## [0.2.3] - 2026-12-07 - Update notices and fleet-safe login
**What changed:** Added a notify-only update checker: the app reads a small `update.json` manifest from GitHub, compares semver, and shows an “update available” banner/button that opens the release page. Nothing is downloaded or installed automatically. Added a Windows minimize button to the widget and dashboard top bar. Added fleet-safety guards: additive 0–20% jitter on probe/retry timers, 0–30 s jitter before automatic logins, a 60-second automatic-login cooldown, a cap of three automatic logins per profile per hour, and a longer transient backoff starting at 60 seconds. Manual “Log in now” bypasses the automatic-login limiter. The portal probe remains a credential-free HTTP health check; the login endpoint is only contacted when a portal is detected.
**Why:** The owner wants update awareness without auto-update risk and wants to avoid a thundering herd or accidental DoS against the campus portal if many students run the app.
**Impact:** Normal connected sessions still probe every 300 seconds and do not touch the login endpoint. Automatic logins are spread out and capped; when paused, the app asks the user to retry manually. The update check is best-effort and never blocks login.
**Follow-ups:** Update `update.json` on every future release, test the Windows minimize button, and record the update/manual download flow in the docs.

## [0.2.2] - 2026-12-07 - Windows Wi-Fi detection fix
**What changed:** Fixed the Windows Wi-Fi snapshot when `Get-NetAdapter -Physical`/`ifType` misses the connected adapter: the query now checks physical media type and interface description, prefers the adapter with a connection profile, falls back to `netsh wlan show interfaces` for the SSID, and handles UTF-16 PowerShell output. The wizard’s “Current connection” banner now uses the fresh scan result instead of only the possibly-stale status snapshot.
**Why:** A tester connected to Wi-Fi saw “No Wi-Fi connection detected” in setup because the status snapshot had no SSID even though the network was connected.
**Impact:** Windows setup should show the connected SSID and allow “Check connection” to pass. The app still compiles on Linux and the PowerShell/netsh path remains hardware-untested.
**Follow-ups:** Re-test Wi-Fi scan/setup on Windows; if the PowerShell command fails, the new log line contains the PowerShell error for diagnosis.

## [0.2.1] - 2026-12-07 - Windows Wi-Fi monitor and guided setup
**What changed:** Added `WindowsWifiMonitor`, a Windows backend that queries the active 802.11 adapter, connection-profile SSID, IPv4 address, gateway, default route and VPN adapters through built-in PowerShell networking cmdlets. The query runs with `CREATE_NO_WINDOW`, polls every 15 seconds, and parses the returned JSON. Added a `scan_wifi` command (Linux `nmcli`, Windows `netsh`) and a setup wizard that lists detected networks, defaults the portal host to `192.168.150.1`, requires the PC to be connected to the chosen SSID before continuing, and creates profiles with a 300-second recheck. Added a clear “Password saved” state to Credentials, a visible/sticky save action to Settings, a post-setup “Start at login” prompt, and a v1→v2 config migration for the old 60-second default. Changed the unsupported-platform error from the misleading “NetworkManager/nmcli is unavailable” to “Wi-Fi monitoring is not supported on this platform”.
**Why:** The v0.2.0 Windows build used `UnsupportedWifiMonitor` and could not read the SSID/IP/gateway. The owner also asked for automatic network collection, a default portal host, a longer recheck interval, clearer saved credentials, a visible Settings save action and a startup prompt.
**Impact:** Windows builds should now detect the active Wi-Fi network and populate the profile/login flow; setup requires a verified Wi-Fi connection. The PowerShell/netsh paths still need a real Windows 11 run. Linux behaviour is unchanged, and existing 60-second intervals migrate to 300.
**Follow-ups:** Verify on Windows hardware, record the result in `docs/device-test-log.md`, and fall back to a native WLAN/IP Helper backend if PowerShell/netadapter is unavailable.

## [0.2.0] - 2026-12-07 - Widget pilot
**What changed:** Bumped the app to `0.2.0` and published the compact-widget build as a new unsigned GitHub pre-release. The release contains the 392×480 taskbar widget, the 980×720 re-themed dashboard, the refreshed icon and the bundled fonts.
**Why:** The owner needs a downloadable Windows installer to run the pending SmartScreen, tray, keyring, autostart and widget-placement tests on real hardware.
**Impact:** `v0.2.0` is a testable unsigned pilot, not a signed final release. Windows remains untested until that hardware pass; Ubuntu/Fedora GUI and the second-person install are still pending.
**Follow-ups:** Record the Windows results in `docs/device-test-log.md`, fix any installer/widget issues, update the AUR package to `0.2.0`, and sign only when funding exists.

## [2026-12-07] - Compact widget shell and refreshed icon
**What changed:** Replaced the always-large dashboard window with a frameless, transparent 392×480 widget based on the supplied design: bottom-right placement, draggable header, compact status/action card, tabs for networks/activity/settings, an expand button that resizes into the dashboard, and a hide-to-tray control. Added a tray toggle to the compact window. Re-themed the expanded dashboard to the same navy/teal palette and Bricolage/Instrument Sans typography, with a dotted page surface and compact cards. Bundled the OFL-licensed fonts and refreshed the app icon (K mark, teal connection ring, green online dot) across the Tauri icon set, dashboard brand and widget. Fixed Hyprland expansion: `float` actions use `on` (not the invalid `set`), and the compositor gets absolute size/position through a Lua script instead of relying on Wayland monitor APIs. Added a `konneva://expand` event so tray re-show returns the webview to widget mode. On Hyprland, a session-only window rule floats the widget; `KONNEVA_DISABLE_HYPRLAND_RULE=1` opts out. Expanded docs/install and the README.
**Why:** The owner asked for a taskbar-adjacent widget instead of a full dashboard as the primary surface, and for the existing app icon to be used and improved.
**Impact:** The default launch is now the compact widget on Omarchy/Hyprland at 125% scale; the dashboard remains available via the expand button and tray menu. Windows remains visually unverified because there is no Windows hardware. GNOME/KDE cannot be positioned by a Wayland client, so the widget opens as a normal window there.
**Follow-ups:** Run the Windows install/launch/tray test, check the widget on GNOME/KDE, and add a compact "pill" state if the widget feels too large at login.

## [2026-12-07] - Phase 8 hardening audit
**What changed:** Ran the plan §8 security/release checklist and recorded evidence in `docs/release-audit.md`: 128 Rust tests, 9 frontend tests, fmt/clippy/deny/audit, npm audit, sentinel/secret scans, explicit keyring stores, no updater/telemetry/shell/fs/http plugins, minimal CSP/capabilities, and app-data permission checks. Hardened config/log storage to `0700` directories and `0600` files on Linux and added tests. CI also caught RUSTSEC-2026-0649 in `serde_json` 1.0.154; the lockfile is patched to 1.0.157. Updated README/support/device logs and the Phase 8 todo.
**Why:** The published pilot needs an honest hardening record before a second person installs it and before signing is revisited.
**Impact:** Automated and security checks are green; the pilot remains unsigned and limited. Windows install/SmartScreen, Ubuntu/Fedora GUI/tray/login and the second-person install are still pending, so the final v1 exit gate is not met.
**Follow-ups:** Collect hardware tester reports, submit the AUR package, and revisit signing/funding at the 2027-03-31 review.

## [2026-12-07] - Publish unsigned pilot v0.1.0
**What changed:** Ran the release workflow on tag `v0.1.0`, downloaded and verified all artifacts, and published a GitHub pre-release titled “Konneva 0.1.0 — UNSIGNED PILOT” with the NSIS `.exe`, `.deb`, `.rpm`, `SHA256SUMS.txt` and `UNSIGNED-PILOT.txt`. Filled the AUR tarball SHA-256 and regenerated `.SRCINFO`. Verified `.deb`/`.rpm` install/remove in Ubuntu 24.04 and Fedora containers.
**Why:** The owner approved an unsigned pilot and asked for a limited pre-release while signing is deferred for budget.
**Impact:** The pilot is public as a pre-release at https://github.com/TalibMushtaq/Konneva/releases/tag/v0.1.0. It is explicitly unsigned and not a final release. Windows install/SmartScreen and Linux GUI/tray/login remain tester/hardware checks.
**Follow-ups:** Keep the pilot limited, collect SmartScreen/install reports, test the AUR package on Omarchy, and revisit signing at the 2027-03-31 review.

## [2026-12-07] - Signing deferred; pilot continues
**What changed:** Recorded that OV code signing is **deferred because there is no budget**. The unsigned pilot remains the first distribution, with a 2027-03-31 review and a future funding/signing decision. Updated decisions, README, support matrix, pilot/OV docs, install/release docs and todo.
**Why:** The owner has no budget for a certificate/identity validation; the project still needs a limited, clearly labelled test release.
**Impact:** No signed Windows release is claimed or planned until funding exists. The release workflow continues to produce labelled unsigned pilots and SHA-256 checksums; OV guidance remains for a future funded path.
**Follow-ups:** Keep the pilot limited, complete the SmartScreen/install tests, and revisit signing at the 2027-03-31 review or when funding is available.

## [2026-12-07] - First Windows release: unsigned pilot
**What changed:** Superseded the immediate OV signing decision with an **unsigned pilot** for the first Windows distribution. Added `docs/unsigned-pilot.md` (scope, limited distribution, SmartScreen/checksum rules, replacement date 2027-03-31), updated decisions/install/support/release/packaging docs, and made the release workflow write `UNSIGNED-PILOT.txt` into the NSIS artifact. OV code signing remains the documented replacement path.
**Why:** The OV certificate is not purchased yet, and presenting an unsigned build as a normal public release would hide the SmartScreen/antivirus risk from students.
**Impact:** CI builds are pilots, not a final release, until signed; no public release is published. The workflow still does not create a GitHub Release. The pilot must use SHA-256, explicit labelling and a limited tester group, and be withdrawn by 2027-03-31 or when OV signing is ready.
**Follow-ups:** Confirm the pilot tester list/channel, test SmartScreen on clean Windows 11, and continue OV procurement for the replacement.

## [2026-12-07] - Choose OV code-signing certificate
**What changed:** Recorded the Windows signing decision as an **OV code-signing certificate** in `docs/decisions.md`, the todo, README, support matrix, install/release docs and packaging notes. Added `packaging/windows/OV-CERTIFICATE.md` covering applicant/organization validation, hardware-token vs. cloud-HSM signing, executable + installer signing, timestamping, verification and release-note fields.
**Why:** Other students will install Konneva; an unsigned public release is not acceptable, and the owner chose OV over Azure Artifact Signing, EV and an unsigned pilot.
**Impact:** The release workflow keeps its PFX hook and unsigned-pilot warning. OV procurement is not started; no certificate, signed artifact or public release exists yet. Most OV certificates use non-exportable hardware tokens, so the likely path is signing on a dedicated Windows machine or using the CA's cloud HSM.
**Follow-ups:** Confirm the legal applicant qualifies for OV, choose a CA/budget/lead time and token-vs-cloud path, sign and verify both binaries, then test SmartScreen on clean Windows 11.

## [2026-12-07] - Phase 7 packaging and release automation
**What changed:** Configured the Tauri bundle for per-user NSIS, WebView2 bootstrapper, deb/rpm dependency names, license metadata, and disabled updater artifacts. Added an AUR `PKGBUILD`/`.SRCINFO`, a Fedora/Ubuntu/Windows release workflow, a signing-ready PowerShell script, `scripts/checksums.sh`, and install/uninstall/support-matrix/release-process/release-notes docs. Updated packaging READMEs and the support matrix with explicit pending hardware/package tests.
**Why:** Other students will install Konneva, so the project needs repeatable artifacts, checksums, signing hooks and honest documentation even when a certificate is not yet available.
**Impact:** CI can build unsigned `.deb`, `.rpm` and NSIS artifacts and a `SHA256SUMS.txt` on demand; no public release is published. The AUR PKGBUILD validates but keeps `sha256sums=('SKIP')` until a tagged tarball exists. Signing remains open; unsigned artifacts are explicitly labelled pilot builds.
**Follow-ups:** Decide Azure/OV/EV versus unsigned pilot; sign and verify both Windows binaries; test install/uninstall on clean Windows 11, Ubuntu LTS and Fedora; fill the AUR checksum and publish the first release.

## [2026-12-07] - Phase 6 live integration and network fixes
**What changed:** Ran the live Phase 6 flow on Omarchy: controlled logout → app login with the keyring credential → independent HTTPS probe; automatic 30 s recheck recovery; Wi-Fi disconnect/reconnect; app restart; log secret scan; and one deliberate wrong-password attempt. Fixed four issues exposed by the run: (1) campus gateways change per connection, so profiles can follow the current private gateway with `useGateway`; (2) plain-HTTP probe success is now weak evidence, with HTTPS-first classification and a portal-root fallback; (3) probe backoff timers now actually re-probe from `Backoff`/`Error`; (4) permanent failures remember the failed profile so a disconnect/reconnect of the same SSID cannot re-enable automatic login. Vault reads/saves in the async supervisor and IPC now run on a blocking thread, avoiding a nested-Tokio panic from the Secret Service store. Added `--login-now` and handling in the single-instance callback.
**Why:** Phase 6 requires a real login, recovery after logout/reconnect/restart, no secret leakage, and proof that a rejected password is never retried.
**Impact:** Live app login returned `LIVE` with one attempt and internet restored in 2 s; automatic recovery, Wi-Fi reconnect and restart passed. The wrong-password run returned `AuthFailed` but exposed the retry-on-flap bug before the fix; the bug is fixed and covered by reducer tests, and the live wrong-password attempt was not repeated to avoid lockout risk. Workspace: 126 passed, 10 ignored; frontend 9/9.
**Follow-ups:** Repeat the wrong-password live check only after a safe test account or IT guidance. Maximum-login-limit/user-agent checks and Windows/Ethernet hardware remain. Packaging/signing is Phase 7.

## [2026-12-07] - Phase 5 system-utility UI
**What changed:** Replaced the status placeholder with a compact UI: sidebar navigation, dashboard (state, profile, SSID/IP/gateway, probe, last/next check, keyring/error banners, actions), 9-step first-run wizard, credentials screen (write-only password, show/hide, read-back save, test warning, clear, session-only indicator), networks screen (list/add/edit/delete/enable, provider dropdown, schema-rendered fields), settings (recheck, probe endpoints, autostart, start minimized, notifications, log level, redact SSID, keyring retry), activity log (filter/copy/clear), and Help (tray, keyring, autostart, SmartScreen, HTTP risk, providers). Added design tokens, dark/light theme, keyboard focus styles and reduced-motion handling.
**Why:** Phase 5 makes the shell usable by a student without a terminal while keeping the password write-only and the security warnings explicit.
**Impact:** `npm test` is 9/9 and `npm run build` passes; CI now runs the frontend tests. The app was smoke-tested on Omarchy in the wizard and dark theme. Backend `clear_log` was added for the Activity screen.
**Follow-ups:** Manual screen-reader and 125% scaling checks remain. A full live login through the UI still needs a saved profile/credentials; v1 has no explicit keyring-mode switch (session-only is the automatic fallback).

## [2026-12-07] - Phase 4 app shell, tray, supervisor and IPC
**What changed:** Added the Tauri shell modules: `supervisor` (one reducer task, monitor/probe/login effects, timers, cancellation, clean shutdown), `config` (atomic save, validation, corrupt backup), `registry`, `autostart` (Linux `.desktop` and Windows HKCU Run), `logging` (redacting formatter + size/count rotation), tray with seven state icons and the complete menu, single-instance plugin, lazy window, `--autostart`, and IPC commands for status, monitoring, login, credentials, profiles, providers, settings, logs, portal opening, keyring retry and quit. Replaced the placeholder dashboard with a minimal status/action panel that listens for `konneva://status`.
**Why:** Phase 4 turns the tested core into a resident desktop app that can run headless-to-tray, keep the supervisor alive when the window is hidden, and expose only safe IPC.
**Impact:** On Omarchy the app opens a `Konneva` window, registers `org.kde.StatusNotifierItem`, logs state transitions, starts hidden with `--autostart`, and a second instance exits in 71 ms. Workspace suite: 122 passed, 9 ignored by default. New dependencies: `tauri-plugin-single-instance`, `winreg` (Windows target) and `async-trait`.
**Follow-ups:** Windows tray/autostart and GNOME-without-AppIndicator need hardware tests. The dashboard is still a Phase 5 status panel; the first-run wizard, full settings/help screens and accessibility pass remain.

## [2026-12-07] - Phase 3 Linux network layer, probes and VPN refusal
**What changed:** Added `NetworkManagerDbusMonitor` (direct zbus backend, device signals + 15 s poll) behind the existing `WifiMonitor` trait, a credential-free `ProbeClient` with three configurable endpoints, redirect/body classification, portal-root observation and Wi-Fi source binding. Added `vpn_active` to `WifiSnapshot`, `NeedsSetup(VpnActive)`, `Event::PreflightFailed`, and conformance scenarios for VPN and preflight failure. Documented the network/probe/privacy model in `docs/network.md` and updated README/Help/testing evidence.
**Why:** Phase 3 needs a direct NetworkManager path, safe internet-vs-portal classification, no credential leakage over the wrong interface, and a hard stop for VPN or unreachable-portal cases.
**Impact:** Omarchy live `nmcli` and D-Bus snapshots agree; the D-Bus monitor emits an initial event and stops cleanly; the live default probe returns `Internet`. Workspace suite: 102 passed, 9 ignored by default. New Linux dependency: `zbus` (tokio feature) in `konneva-net`; `futures-util` for the signal stream. Mock probe tests cover 204, expected body, portal redirect, portal root, timeout, refused, TLS failure and endpoint fallback.
**Follow-ups:** Windows WLAN/IP Helper, Ethernet+Wi-Fi, live radio/SSID/suspend transitions and Ubuntu/Fedora remain hardware gates. Supervisor wiring for `PreflightFailed` lands in Phase 4.

## [2026-12-07] - Phase 2 keyring diagnostics and locked handling
**What changed:** Added `KeyringDiagnostics`, `OsKeyringVault::diagnose()`, `retry()` and a Linux Secret Service `Locked` preflight using zbus so the store cannot silently auto-unlock a locked collection. Added a source-level no-disk guard for `SessionVault`, an isolated keyring-session script (`scripts/test-keyring-sessions.sh`) covering missing/locked/recreated stores, a CI dependency check for explicit stores (`scripts/check-vault-stores.sh`), `docs/keyring.md`, and README/Help copy for the session-only trade-off.
**Why:** Phase 2 requires the backend name/status, a keyring doctor, a manual retry path, locked/missing handling without loops, and proof that the session fallback never touches disk.
**Impact:** Normal, locked, missing and recreated/orphaned Secret Service paths are verified on Omarchy (`Ok`, `Locked`, `Unavailable`, and a clean re-save respectively). The vault now performs one D-Bus `Locked` check per operation on Linux; a missing bus returns immediately instead of waiting for D-Bus activation.
**Follow-ups:** Windows Credential Manager still needs a device test. The dashboard banner, Retry button and in-app Help remain Phase 5; `docs/keyring.md` holds the copy they will use. `scripts/test-keyring-sessions.sh` reproduces the missing/locked/recreated cases in a disposable session.

## [2026-12-07] - Complete Phase 1 core tasks
**What changed:** Added a `tracing_subscriber` formatter wrapper (`RedactingFormat`), key/value/header/URL/email/sentinel redaction, and a size/count `LogRotation` helper. Extended the reducer with gateway/SSID matching (gateway-only fallback when the SSID is unreadable), provider-availability checks (`MissingProvider`), a periodic `ProbeTimerFired` event, an atomic `LoginGate`, and property tests for all seven invariants. Added guard-rule validation, provider-selection without auto-pick, a shared `run_single_login_contract` helper, 23 Sophos tests covering the 15 portal scenarios, 13 conformance scenarios (including profile switch, gateway mismatch, missing provider and session expiry), and a guarded-client integration test against the Python mock portal.
**Why:** Phase 1’s exit gate requires the pure core, provider contract, guard, redaction and conformance evidence to be complete before the supervisor and UI depend on them.
**Impact:** `cargo test --workspace` is 87 passed / 2 ignored by default (the OS keyring and live `nmcli` tests remain ignored). Data/usage-limit mapping is synthetic because the college plan does not produce it; maximum-limit and expiry still need controlled live confirmation. The app shell still has no tray or dashboard.
**Follow-ups:** Confirm maximum-login-limit and expiry shapes live only with explicit approval. Keep `cargo deny` licenses current when dependencies change. Phase 4 must wire the redaction formatter and `LoginGate` into the supervisor.

## [2026-12-07] - Capture generic invalid-credential response
**What changed:** Sent exactly one non-retrying `POST /login.xml` to the college portal with a deliberately nonexistent username and an invalid password. Captured HTTP 200 `text/xml`: `<status>LOGIN</status>`, message “Login failed. Invalid user name/password. Please contact the administrator.”, no `Set-Cookie`, and an unaffected internet session. Replaced the inferred `docs/fixtures/sophos/captured/login-response-login.xml` with the sanitized real capture and updated the protocol doc, Phase 0 guide, fixture provenance, provider module comment, device log and decisions. Marked the data/usage-limit response as not applicable on the college plan.
**Why:** Phase 0 needed the real invalid-credential shape instead of an inference from the portal JavaScript.
**Impact:** The provider’s `LOGIN → InvalidCredentials` mapping now runs against a real captured fixture. This capture proves the portal’s generic invalid-credential path but not a real account’s wrong-password path; no real account was touched and no retry occurred.
**Follow-ups:** Maximum-login-limit, expiry and user-agent checks remain. A valid-account wrong-password confirmation is optional and still requires the username plus explicit approval.

## [2026-12-07] - Confirm automated-login policy
**What changed:** Recorded the project owner’s confirmation that automated login is allowed on the college network and is already done in practice. Updated `docs/protocol-sophos.md`, `docs/phase-0/README.md`, `docs/decisions.md` and `README.md`; the local plan/todo now separate automated-login permission from redistribution permission.
**Why:** The Phase 0 discovery checklist required the acceptable-use answer before claiming portal support or encouraging other students to use the tool.
**Impact:** Automated login is no longer an open policy question. Distribution to other students remains unconfirmed, and no dedicated test account was provided, so failure/limit/expiry attempts still use the owner’s account only with explicit approval.
**Follow-ups:** Confirm permission to distribute Konneva to other students before release. Keep raw captures, credentials and cookies out of the repository.

## [2026-12-06] - Phase 0.4 Tauri/Vite scaffold and toolchain record
**What changed:** Turned `src-tauri/` into the Tauri app package (`build.rs`, `src/main.rs`, `src/lib.rs`, `tauri.conf.json`, `capabilities/default.json`, generated desktop/bundle icons) while keeping it as the Cargo workspace root. Added `ui/` with Vite 8, React 19, TypeScript and a placeholder dashboard, plus `konneva-testkit` with documented-range Wi-Fi/probe fixtures and a recording `PortalHttp`. Pinned Rust `1.96.1`, added `deny.toml`, and added UI, `windows-latest`, `cargo audit` and `cargo deny` CI jobs (the Linux Rust job installs GTK/WebKitGTK/rsvg headers now that the app crate is in the workspace). Recorded exact versions in `docs/toolchain.md` and partial D0 evidence in `docs/stack-decision.md`, including the fresh-clone UI-before-Rust build order.
**Why:** Phase 0.4 requires a checked-in desktop shell, strict CSP, minimal capabilities and reproducible toolchain evidence before tray/supervisor work starts. The Windows CI job catches MSVC/WebView2 build drift without pretending a physical machine was tested.
**Impact:** `cargo test --workspace` now includes the app crate and testkit (57 passed, 2 ignored by default on Omarchy). CI must build the dashboard before Rust checks because `tauri::generate_context!` embeds `ui/dist`. New local dev dependency: `ui/node_modules/@tauri-apps/cli` 2.13.0. The production window stays hidden until the Phase 4 tray exists; debug builds show it.
**Follow-ups:** CI run `47685135273` passed all five jobs, including `rust-windows` (compile only). A physical Windows 11 prerequisite check, window test and installer remain. The tray, supervisor, autostart and the real dashboard remain Phase 4/5. D0 network transitions, multi-homed HTTP and GNOME/KDE rows are still blank.

## [Unreleased]

### Added

- Internal product/engineering plan and phased implementation checklist (kept out of the public repository).
- Protocol-independent Rust core workspace:
  - `konneva-types`: redacted credentials, profiles, provider config, settings schema, Wi-Fi/probe/HTTP value types.
  - `konneva-provider-api`: `PortalProvider`/`PortalHttp` contracts, typed login results, capabilities and guard rules.
  - `konneva-state`: vendor-neutral reducer, bounded backoff, profile matching and invariant tests.
  - `konneva-redact`: URL/header redaction helpers.
  - `konneva-net`: guarded HTTP client with no redirects, no proxy, host/port/scheme/path pinning, private-IPv4 enforcement for HTTP, source binding, timeouts and a response-size cap.
  - `konneva-vault`: OS keyring integration with explicit Windows/Secret Service stores, read-back verification, self-test, and a memory-only session fallback.
- Rust CI job: format, clippy and workspace tests.
- Guarded-client tests: allowed GET/POST, redirect refusal, public-host refusal, wrong host/port/path, URL userinfo, credential-query refusal, timeout and body cap.
- Vault tests: session round-trip, encode/decode, missing entries, typed error statuses; the OS keyring round-trip passed on Omarchy/Hyprland with GNOME Keyring Secret Service on 2026-12-06.
- Conformance runner and shared scenarios: internet/no login, portal success, invalid credentials, session limit, foreign SSID, transient backoff, user retry and stop/cancel.
- Phase 0 Sophos capture: portal root/client JS read-only, exact `/login.xml` request shape, controlled logout (`LOGIN`) and one fresh login (`LIVE`). Internet restored; no credentials stored; failure/limit/expiry still pending.
- `konneva-provider-sophos`: detection, config validation, one-attempt `/login.xml` request builder and `LIVE`/`LOGIN`/`CHALLENGE` mapping, with contract tests against the captured/sanitized fixtures.
- Linux Wi-Fi monitor: `nmcli` event stream + 15-second poll fallback, SSID/IPv4/gateway/default-route snapshot, foreign-interface-safe parsing and source-address TCP preflight. Live snapshot verified on Omarchy/NetworkManager.
- Branding assets: 1024×1024 Konneva app icon in SVG and PNG.
- Phase 0 discovery scaffolding: capture guide, protocol template, fixture layout, HAR report generator, sanitization helper, secret scan, device-test-log template, stack-decision template and threat-model draft.
- Conformance scenario format, Windows/Linux packaging notes and a Linux `.desktop` template.
- Synthetic Sophos-like fixtures and a local mock portal server for development. These are synthetic and must not be treated as protocol truth.
- Initial CI check for repository secrets and mock-portal syntax.

### Changed

- Confirmed v1 scope: Konneva + Sophos, Windows 11 + Linux, distribution to other students.
- Elevating Windows signing and release distribution to a v1 release requirement.
- Linux v1 support set to Arch/Omarchy 4, Ubuntu LTS and Fedora.
- Release hosting set to GitHub Releases + AUR.
- License set to MIT.
- Code paused pending the real Phase 0 Sophos portal capture.
