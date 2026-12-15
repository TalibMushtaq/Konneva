# Network layer

Konneva identifies the Wi-Fi network, probes for real internet access, and only
then sends credentials. It never bypasses the portal, a VPN, or the routing
table.

## Wi-Fi monitors

All backends implement the same `WifiMonitor` trait:

| Platform | Backend | Status |
|---|---|---|
| Linux | `nmcli` event stream + 15 s poll (`LinuxNmcliMonitor`) | Implemented, live snapshot verified |
| Linux | Direct NetworkManager D-Bus (`NetworkManagerDbusMonitor`) | Implemented, live snapshot and start/stop verified |
| Windows | PowerShell networking query + `netsh` + 15 s poll (`WindowsWifiMonitor`) | Implemented; compile-checked, hardware verification pending |
| Other | Typed `Unavailable` | Placeholder |

The D-Bus backend reads `DeviceType`, `State`, `Ip4Config`, `ActiveAccessPoint`,
`Ssid`, `Default` and `Vpn` properties. It subscribes to NetworkManager device
signals and keeps a 15-second poll fallback. It never changes a connection.

`WifiSnapshot` carries SSID, IPv4, gateway, interface, default-route state and
`vpn_active`. A VPN/WireGuard connection sets `vpn_active`; the reducer then
returns `NeedsSetup(VpnActive)` and sends no credentials. Konneva does not try to
force traffic around the VPN.

### Fresh current-Wi-Fi details

`current_wifi()` asks the OS for a fresh snapshot (SSID, IPv4, gateway, interface,
default route and VPN state) instead of using the supervisor cache. The desktop
**Use current Wi-Fi** button calls this through the `current_wifi` IPC command;
Android uses `NetworkReader.read()`. A failed read leaves manually typed SSID
input untouched.

### Campus Wi-Fi reconnection (desktop)

Konneva remembers the **exact** SSID and interface only after observing a
configured enabled campus profile connected. Recovery starts disarmed after every
app launch, so launching while disconnected never joins a network by itself.

Rules:

- If the previous campus network disconnects, scan for that exact SSID every 15 s.
- If it is present, recheck the live snapshot immediately before joining. Only a
  conclusively disconnected Wi-Fi state proceeds.
- Linux activates an existing NetworkManager profile by UUID after confirming its
  `802-11-wireless.ssid` matches. Windows activates an existing WLAN profile after
  confirming its profile SSID matches. Neither creates a profile nor reads/passes
  Wi-Fi passwords.
- Seeing **any other connected SSID**, an unreadable SSID, VPN active, monitoring
  stop, profile removal, network-unavailable state or app shutdown cancels
  reconnection and clears/disarms the target. After a foreign network is seen,
  recovery stays disarmed until a configured campus network is connected again.
- A missing saved OS profile stops that attempt without creating one.
- Android 10+ does not permit normal apps to force saved-network reconnection;
  Android provides **Open Wi-Fi settings** instead.

Reconnection only restores Wi-Fi association. Portal login still requires a fresh
campus snapshot, normal guards, and the random 20–30 second automatic-login wait.

### Portal host follows the gateway

Some campus networks hand out a different default gateway per connection
(observed: `192.168.150.1` and `192.168.20.1` for the same SSID). A fixed portal
host therefore breaks after roaming/DHCP changes. The profile setting
`useGateway` makes the current private Wi-Fi gateway the portal host while still
requiring the configured SSID and provider detection. The fixed `portalHost` is
kept as a fallback/hint. This is the default for new profiles.

## Probes

`ProbeClient` is credential-free and bound to the Wi-Fi IPv4 address so a
multi-homed machine does not measure the wrong interface.

Default endpoints:

- `https://connectivitycheck.gstatic.com/generate_204` (expects 204)
- `http://detectportal.firefox.com/success.txt` (expects 200 + `success`)
- `https://www.cloudflare.com/cdn-cgi/trace` (expects 200)

**Privacy:** probes contact these third parties. They carry no credentials,
cookies or account data; the request is a plain GET with Konneva's user agent.
The endpoint list is configurable in Settings.

Classification:

| Observation | Result |
|---|---|
| Strong (HTTPS) expected status/body | `Internet` |
| 3xx redirect (not followed) | `PortalIntercept` |
| 2xx with an unexpected body | `PortalIntercept` |
| All strong probes fail, portal root answers | `PortalIntercept` |
| All endpoints unreachable / timeout / TLS failure | `NoInternet` |
| Responses but none recognised | `Unknown` |

A plain-HTTP success alone is weak evidence because a transparent proxy or
portal can inject it. The default probes are HTTPS-first; the HTTP endpoint is
kept only as a fallback and never by itself declares internet. On
`PortalIntercept`, the client may fetch the configured portal root once,
read-only, to build a `ProbeObservation` for provider detection. Redirects are
never followed and the body is capped at 256 KiB.

## Source binding and preflight

- The guarded login client binds `local_address` to the Wi-Fi IPv4.
- The probe client binds the same address.
- `preflight_tcp_from(wifi_ip, portal_host, port, timeout)` proves the portal is
  reachable over Wi-Fi before credentials are sent.
- A failed preflight produces `Event::PreflightFailed`, which moves the reducer
  to `NeedsSetup(NetworkUnavailable)`, shows a message and sends no login.
- The supervisor wiring for that event lands with Phase 4.

## VPN and multi-homed machines

- VPN/WireGuard active → `NeedsSetup(VpnActive)`, no credentials, explanatory
  log/notification.
- Ethernet + Wi-Fi: both clients bind to the Wi-Fi IPv4; the real-hardware
  check remains Phase 3/6 because it needs a second interface.
- Do not bypass or modify routes, firewall rules or VPN configuration.

## Evidence

| Date | Check | Result |
|---|---|---|
| 2026-12-07 | `nmcli` live snapshot | PASS |
| 2026-12-07 | NetworkManager D-Bus live snapshot | PASS |
| 2026-12-07 | D-Bus vs `nmcli` snapshots agree | PASS |
| 2026-12-07 | D-Bus monitor initial event + clean stop | PASS |
| 2026-12-07 | Live default probe | PASS (`Internet`) |
| 2026-12-07 | Controlled logout → app login | PASS (1 attempt, `LIVE`, internet restored in 2 s) |
| 2026-12-07 | Automatic portal recovery | PASS (30 s recheck; login success) |
| 2026-12-07 | Wi-Fi disconnect/reconnect | PASS (internet and SSID restored; no credential retry loop) |
| Pending | Wi-Fi off/on, switch SSID, suspend/resume | Manual hardware test |
| Pending | Ubuntu/Fedora | Needs those machines |
| Pending | Ethernet + Wi-Fi source check | Needs Ethernet |
| Pending | Windows WLAN/IP Helper | Needs Windows hardware |
