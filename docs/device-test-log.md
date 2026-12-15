# Device test log

> A platform or provider is **not supported** until it has a row here with real evidence.
> A blank cell is not a pass. VMs do not prove Wi-Fi hardware behaviour; label them.

## Rules

- One row per tested OS/desktop/provider combination.
- Record exact versions and the build/commit tested.
- Link screenshots, logs or command output; never link raw credentials or cookies.
- Mark **PASS**, **FAIL**, **PARTIAL** or **SKIP** with a reason.
- Re-test after changes to the Wi-Fi monitor, keyring, tray, autostart, provider or installer.
- Do not list a Linux distro/desktop as supported unless it has a row.

## Component evidence (not full app support)

| Date | Component | Environment | Test | Result |
|---|---|---|---|---|
| 2026-12-06 | Vault | Omarchy/Hyprland + GNOME Keyring Secret Service | OS keyring write/read/delete round-trip | PASS |
| 2026-12-06 | Sophos portal capture | College Wi-Fi; Omarchy/Hyprland | Portal root + client JS read-only; controlled logout → one fresh login | PASS (logout `LOGIN`, fresh login `LIVE`, internet restored; no retry; limit/expiry not tested then) |
| 2026-12-06 | Sophos provider | Host tests + captured/sanitized fixtures | Detection, request shape, `LIVE`/`LOGIN`/`CHALLENGE`, CDATA, 500, timeout, HTML | PASS (11 tests) |
| 2026-12-07 | Sophos invalid credential | College Wi-Fi; Omarchy/Hyprland | One non-retrying POST to `/login.xml` with a nonexistent username and invalid password | PASS (HTTP 200 `text/xml`, `<status>LOGIN</status>`, generic “Invalid user name/password” message, no `Set-Cookie`, internet session unaffected; not a real-account wrong-password test) |
| 2026-12-07 | Guarded HTTP + synthetic portal | Local loopback; Omarchy/Hyprland | `cargo test --test mock_portal`: guarded client → Python mock → Sophos provider | PASS (success, invalid, session limit, data limit, unexpected HTML; 1 test) |
| 2026-12-07 | Redaction/logging helpers | Host tests | Sentinel values, headers, URLs, key/value pairs, emails, `tracing` formatter wrapper, rotation | PASS (6 tests) |
| 2026-12-07 | Vault locked keyring | Private D-Bus session + GNOME Keyring, locked login collection | Vault diagnose/self-test | PASS (`Locked`, no auto-unlock, no loop) |
| 2026-12-07 | Vault missing Secret Service | Private D-Bus address with no service | Initialize/diagnose | PASS (`Unavailable`, immediate) |
| 2026-12-07 | Session-only vault | Host test + source guard | Save/load/clear plus no-disk source check | PASS (memory-only, no `std::fs`/file APIs) |
| 2026-12-07 | Vault recreated/orphaned keyring | Private D-Bus session, deleted keyring files, restarted daemon | Seed, delete, restart, load/save again | PASS (old entry gone, re-save works, no loop) |
| 2026-12-07 | NetworkManager D-Bus monitor | Omarchy/Hyprland + NetworkManager | Live snapshot, compare with `nmcli`, start/stop initial event | PASS (interface/SSID/IP/gateway/default route agree) |
| 2026-12-07 | Probe client | Omarchy/Hyprland + current Wi-Fi | Default credential-free probes bound to the Wi-Fi IPv4 | PASS (`Internet`) |
| 2026-12-07 | VPN/preflight state | Host reducer tests + conformance | Active VPN and failed preflight stop before credentials | PASS (no probe/login; setup message) |
| 2026-12-07 | App shell tray | Omarchy/Hyprland + Quickshell | `tauri dev`: window, tray item, state log | PASS (no panic; StatusNotifierItem registered) |
| 2026-12-07 | Autostart | Omarchy/Hyprland | `cargo run -- --autostart` | PASS (hidden window, supervisor running) |
| 2026-12-07 | Single instance | Omarchy/Hyprland | Launch a second `konneva --autostart` | PASS (second process exited in 71 ms) |
| 2026-12-07 | UI shell | Omarchy/Hyprland + Tauri | Wizard/dashboard smoke test, dark theme | PASS (screenshot; `npm test` 9/9) |
| 2026-12-07 | Compact widget | Omarchy 4.5 / Hyprland 0.56.2, 125% scale | Frameless 392×480 widget at bottom-right, expand/collapse to 980×720 dashboard, hide-to-tray and reveal | PASS (visual check; Hyprland session rule floats/positions it; Windows/GNOME/KDE still unverified) |
| 2026-12-06 | Linux Wi-Fi monitor | Omarchy/Hyprland + NetworkManager | Live `nmcli` snapshot (interface/SSID/IP/gateway/default route) + parser/preflight tests | PASS |
| 2026-12-06 | Tauri shell scaffold | Omarchy 4.5.0 / Hyprland 0.56.2 / Wayland | `tauri dev`: strict CSP, hidden-by-default config, debug window shown, Vite dashboard embedded | PASS (mapped, visible window titled `Konneva`, class `konneva`, `xwayland: false`; no startup error) |
| 2026-12-07 | Windows build toolchain | GitHub Actions `windows-latest` | `cargo check --workspace` after building the dashboard | PASS (compile only; no window, WLAN, keyring or installer test on physical Windows yet) |
| 2026-12-07 | Live app login | College Wi-Fi (SSID redacted); Omarchy/Hyprland | Controlled logout → app `--login-now` with stored keyring credential → independent HTTPS probe | PASS (`LIVE`, exactly 1 login attempt, internet restored in 2 s) |
| 2026-12-07 | Automatic recovery | College Wi-Fi (SSID redacted); 30 s recheck | Controlled logout while app stayed running | PASS (portal detected on the next probe; 1 attempt, `LIVE`, internet restored) |
| 2026-12-07 | Live wrong password | College Wi-Fi (SSID redacted) | One deliberate wrong-password attempt with the real username | PASS for portal (`LOGIN` → `AuthFailed`); **found a retry-on-network-flap bug** (5 attempts). Fixed with permanent-failure profile lockout; not repeated live to avoid lockout risk. Reducer/conformance tests now cover zero retry. |
| 2026-12-07 | Wi-Fi disconnect/reconnect | College Wi-Fi (SSID redacted); NetworkManager | `nmcli device disconnect wlan0` → reconnect after 5 s | PASS (same SSID, internet restored within 1 s, no credential loop) |
| 2026-12-07 | App restart | College Wi-Fi (SSID redacted) | Stop/start the binary with the saved profile/keyring | PASS (`Connected`; secret-service backend; no session-only fallback) |
| 2026-12-07 | Log secret scan | Live app log | Grep for username, password, cookies and Authorization headers | PASS (all clean; one login attempt/success logged) |
| 2026-12-07 | Gateway follow | College Wi-Fi; two different DHCP gateways | Same SSID after reconnect with changed gateway | PASS after adding `useGateway`; fixed-host mode correctly produced `GatewayMismatch` |
| 2026-12-07 | Release artifacts | GitHub Actions `Release artifacts` run 47773026282 | Build `.deb`/`.rpm`/NSIS + `SHA256SUMS.txt` from tag `v0.1.0` | PASS (4 artifacts; checksums verified) |
| 2026-12-07 | Ubuntu package | Ubuntu 24.04 Docker container | Install/remove `Konneva_0.1.0_amd64.deb` | PASS (binary, desktop entry, icons present; no GUI/login test) |
| 2026-12-07 | Fedora package | Fedora Docker container | Install/remove `Konneva-0.1.0-1.x86_64.rpm` | PASS (binary, desktop entry, icons present; no GUI/login test) |
| 2026-12-07 | Unsigned pilot published | GitHub Releases | Pre-release `v0.1.0` with artifacts and checksums | PASS (pre-release, 5 assets; Windows install/SmartScreen still pending) |
| 2026-12-07 | Widget pilot artifacts | GitHub Actions `Release artifacts` run 47805460053 | Build `.deb`/`.rpm`/NSIS + `SHA256SUMS.txt` from tag `v0.2.0` | PASS (4 artifacts; checksums verified) |
| 2026-12-07 | Unsigned pilot v0.2.0 | GitHub Releases | Pre-release `v0.2.0` widget build | PASS (pre-release, 5 assets; Windows install/SmartScreen still pending) |
| 2026-12-07 | Windows Wi-Fi + guided setup pilot | GitHub Actions `Release artifacts` run 47816640280 | Tag `v0.2.1`; Windows monitor, `scan_wifi`, portal-host guide | PASS (4 artifacts; checksums verified; Windows runtime/login still pending) |
| 2026-12-07 | Unsigned pilot v0.2.1 | GitHub Releases | Pre-release `v0.2.1` | PUBLISHED (Windows install/SmartScreen still pending) |
| 2026-12-07 | Unsigned pilot v0.2.2 | GitHub Releases | Pre-release `v0.2.2`; Windows SSID detection fix | PUBLISHED (Windows runtime/install still pending) |
| 2026-12-07 | Unsigned pilot v0.2.3 | GitHub Releases | Pre-release `v0.2.3`; update notices, fleet guards, minimize | PUBLISHED (Windows runtime/install still pending) |
| 2026-12-07 | Windows 11 owner run | Windows 11; version/build to be recorded | `v0.2.3` install, SmartScreen, widget, tray, keyring, autostart, uninstall and portal login | PASS (owner-confirmed on real hardware; record exact build in the next update) |
| 2026-12-07 | Omarchy package build | Arch x86_64 host; Omarchy | `makepkg` 0.2.3 package, extract, `ldd` | PASS (package built, binary deps resolve) |
| 2026-12-07 | Omarchy package install/launch | Omarchy/Arch host | `sudo pacman -U konneva-0.2.3-1-x86_64.pkg.tar.zst`; launch `/usr/bin/konneva` | PASS (installed; widget opened, Wi-Fi connected; package is unsigned) |
| 2026-12-07 | Website deployment | Vercel custom domain | https://konneva.dartalib.tech | PASS (live; v0.2.3, Windows and Omarchy direct links render; archive links resolve) |
| 2026-12-07 | Android emulator smoke test | Android 17 x86_64 emulator | Install release APK, grant permissions, save login, start service | PASS (UI, foreground service, “Connected” state and ongoing notification with Log in now/Open actions; no real portal login) |
| 2026-12-08 | Android v1.0.0 UI and SSID variants | Android 17 x86_64 emulator | Install signed 1.0.0 APK; check version/author, presence toggle; save “AndroidWifi 5G” while connected to “AndroidWifi” | PASS (v1.0.0 + author shown; count toggle present; band variant matched and saved name normalized to “AndroidWifi”) |
| 2026-12-08 | Presence API contract | Local Next.js + mock Upstash pipeline | POST two install IDs, read stats, deactivate one | PASS (active/device/today counts update; active removal works; unconfigured mode hides the counter) |
| 2026-12-08 | v1.0.0 build and package | GitHub Actions + Omarchy/Arch host | Tag `v1.0.0`; Windows NSIS, `.deb`, `.rpm`; local `makepkg` | PASS (workflow and checksums green; `konneva-1.0.0-1-x86_64.pkg.tar.zst` built) |
| 2026-12-08 | v1.0.1 retry scheduling | Rust reducer + Android build | Transient and unexpected login results; settle delay; one-login guard and hourly cap | PASS (5/10/20 s retry schedule, invalid credentials still pause, UI shows “Retrying…”, Android compiles) |
| 2026-12-15 | Plaintext vault + login delay + reconnect policy | Local workspace | `cargo test --workspace`, clippy, UI tests/build, Android `assembleDebug` | PASS (Rust 154 passed/10 ignored; UI 18 passed; APK debug build). Hardware reconnect, Windows saved-profile activation, and physical current-Wi-Fi button still pending |

## Test matrix

| Date | Tester | OS / desktop | Version | Provider | Build | Tray | Wi-Fi events | Keyring | Autostart | Login | Reconnect | Expiry | Sleep/resume | Exit | Install | Uninstall | Result | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07 | Talib | Omarchy / Hyprland | 4.5.0 / 0.56.2 | Sophos | working tree after Phase 6 | PASS | PASS | PASS | PASS (hidden launch) | PASS | PASS | PASS (controlled logout) | [ ] | [ ] | [ ] | [ ] | PARTIAL — live login/recovery verified; install/sleep/exit still pending | component rows above; logs under app data (SSID redacted) |
|  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
|  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |

## Environment details to record

- Windows: edition, build, WebView2 version, credential manager, Wi-Fi adapter/driver.
- Linux: distro, kernel, desktop/compositor, NetworkManager version, Secret Service provider, WebKitGTK version.
- Omarchy: Omarchy version, Hyprland version, Quickshell/omarchy-shell version, tray plugin version.
- Provider: Sophos product/firmware version if visible, portal host/port (use a documentation placeholder in the public table), test account type.

## Scenario checklist per environment

- [ ] Tray icon visible and menu actions work.
- [ ] Tray left-click behaviour recorded (supported or not).
- [ ] Wi-Fi connect/disconnect event received.
- [ ] SSID / IPv4 / gateway correct.
- [ ] Keyring write/read/delete works.
- [ ] Locked/missing keyring handled without a loop.
- [ ] Autostart launches after login.
- [ ] Login succeeds on the college Wi-Fi.
- [ ] Recovery after reconnect.
- [ ] Recovery after session expiry.
- [ ] Invalid password: exactly zero automatic retries.
- [ ] Sleep/resume behaves.
- [ ] Ethernet + Wi-Fi source check passes or fails safely.
- [ ] Exit leaves no process.
- [ ] Install without admin.
- [ ] Uninstall removes autostart and leaves no process.
- [ ] No secrets in logs.

## Startup notes

Add a short note for every environment:

```text
OS:
Desktop:
Network manager:
Secret Service:
Tray host:
Build/commit:
Tester/date:
Known issues:
```
