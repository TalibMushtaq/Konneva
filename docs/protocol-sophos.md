# Sophos captive portal — protocol document

**Status: fresh logout→login success verified on 2026-12-06; generic invalid-credential response captured on 2026-12-07.**
**Provider ID:** `sophos`
**Owner:** Talib
**Last updated:** 2026-12-07

> This document is the single source of truth for the Sophos provider. The portal page and client JavaScript were captured read-only. A controlled logout→fresh-login cycle then captured both response shapes: logout returned `LOGIN`, and exactly one fresh login POST returned `LIVE`. A later non-retrying invalid-credential POST with a deliberately nonexistent username captured the portal’s generic `LOGIN` failure message. On 2026-12-07 the desktop app logged in through the stored keyring credential after a controlled logout, auto-recovered on its next probe, survived a Wi-Fi disconnect/reconnect, and a deliberate wrong password returned `LOGIN`/`AuthFailed`. That run exposed a retry-on-network-flap bug (now fixed and covered by reducer tests); it was not repeated live to avoid lockout risk. Maximum-login-limit and user-agent checks remain pending; the college plan does not expose a data/usage-limit response, so that case is not applicable. Do not claim the remaining cases until they are captured.
>
> The campus gateway changes between connections for the same SSID (observed `192.168.150.1` and `192.168.20.1`). New profiles therefore support `useGateway`: the current private Wi-Fi gateway becomes the portal host while the SSID must still match. A fixed `portalHost` remains available.

## 0. Capture summary

| Item | Result |
|---|---|
| Network | College Wi-Fi (SSID redacted) |
| Portal reachability | `http://<private-gateway>:8090/` returned a 200 HTML login page |
| Portal product | Sophos/Cyberoam captive portal; page loads `cyberoamAjax.js` and `validation/httpclient.js` |
| Page title | “Sign in to access this network” |
| Login endpoint | `POST /login.xml`, `application/x-www-form-urlencoded` |
| Login body | `mode=191&username=…&password=…&a=<epoch-ms>&producttype=0` (optional `state` on challenge) |
| Response classification | XML `<status>` values `LIVE`, `LOGIN`, `CHALLENGE` |
| Logout endpoint | `POST /logout.xml` with `mode=193`, `username`, `a`, `producttype=0` |
| Live-check endpoint | `GET live?mode=192&username=…&a=…&producttype=0` (portal JS only; not used as keepalive) |
| CSRF / hidden fields | None observed |
| Cookies on GET `/` | None observed |
| Credentials submitted | **One logout POST (no password), one fresh login POST, and one invalid-credential POST with a nonexistent username; none stored** |
| Live test result | Logout → `<status>LOGIN</status>`; fresh login → HTTP 200 `text/xml`, `<status>LIVE</status>`; no `Set-Cookie`; internet restored |
| Invalid-credential result | HTTP 200 `text/xml`; `<status>LOGIN</status>`; generic “Invalid user name/password” message; no `Set-Cookie`; internet session unaffected |
| Transport | HTTP; the fresh login POST traversed the local network in cleartext |

The full vendor page and JavaScript are not copied into the repository. The committed fixture is a reduced, sanitized excerpt. Raw captures stay outside git.

## 1. Confidence tags

| Tag | Meaning |
|---|---|
| `[Captured]` | Observed from the real college portal on 2026-12-06 |
| `[Docs]` | Read in official documentation |
| `[Community]` | Found in a public sample/forum; plausible, must be verified |
| `[Inference]` | Engineering reasoning; not confirmed |
| `[Phase 0]` | Must still be answered from the real portal |

## 2. Captured facts

- The portal is served over **HTTP** on port **8090** at the Wi-Fi gateway. `[Captured]`
- `GET /` returns `200 text/html` with title “Sign in to access this network” and references `/javascript/cyberoamAjax.js` and `/javascript/validation/httpclient.js?ver=39625`. `[Captured]`
- Page variables include `loginType = '0'` (credential login), `producttype = Client.WEB = 0`, `userportalport = 4443`, `preserveCaptivePortal = 'Y'`, `keepaliverequest = 'N'`. `[Captured]`
- The login form has `username` and `password` inputs with `maxlength=60`; no hidden CSRF token or hidden login fields were observed. `[Captured]`
- `submitRequest()` builds a form-urlencoded body:
  - `mode=191`
  - `username=<encodeURIComponent(username)>`
  - `password=<encodeURIComponent(password)>`
  - `a=<Date.now()>` (epoch milliseconds)
  - `producttype=0` for a desktop web browser
  - `state=<challenge-state>` only when a previous response returned `CHALLENGE`
  and sends it with `POST` to `login.xml`. `[Captured]`
- The response handler parses XML and classifies by `<status>`:
  - `LIVE` → signed in
  - `LOGIN` → rejected / logged out
  - `CHALLENGE` → challenge flow; store `<state>` for the next request
- A `<message>` element carries user-facing text. `[Captured for status semantics]`
- A controlled `POST /logout.xml` (`mode=193`, no password) returned `200 text/xml`:
  ```xml
  <requestresponse>
    <status>LOGIN</status>
    <message>You've signed out</message>
  </requestresponse>
  ```
  `[Captured]`
- Immediately after logout, exactly one fresh `POST /login.xml` returned `200 text/xml` with this exact sanitized shape (no account identifier stored):
  ```xml
  <requestresponse>
    <status>LIVE</status>
    <message>You are signed in as {username}</message>
    <logoutmessage>You have successfully logged off</logoutmessage>
    <state></state>
    <user></user>
  </requestresponse>
  ```
  This is a verified fresh login, not an already-authenticated response. No `Set-Cookie` header was observed. Internet access was independently confirmed with HTTP 204 and HTTPS 200 probes. `[Captured]`
- A controlled invalid-credential `POST /login.xml` used a deliberately nonexistent username and an invalid password. It returned HTTP 200 `text/xml` with this generic shape, no `Set-Cookie`, and did not disturb the existing internet session:
  ```xml
  <requestresponse>
    <status><![CDATA[LOGIN]]></status>
    <message><![CDATA[Login failed. Invalid user name/password. Please contact the administrator. ]]></message>
    <logoutmessage><![CDATA[You have successfully logged off]]></logoutmessage>
    <state><![CDATA[]]></state>
    <user><![CDATA[]]></user>
  </requestresponse>
  ```
  This proves the portal's generic invalid-credential shape. It does **not** prove that a real account's wrong-password path differs; Sophos deliberately returns the same message for an unknown user and a bad password. `[Captured]`
- Logout uses `POST logout.xml` with `mode=193`, `username`, `a`, `producttype=0`. `[Captured from JS]`
- The portal JS has a live-check request: `GET live?mode=192&username=<lowercased>&a=<epoch-ms>&producttype=0`, expecting an XML response with `ack`, `nack`, `live_off` or `login_again`. **Konneva must not use this as a keepalive mechanism.** `[Captured from JS]`
- The portal sets `producttype` to `0` (web), `1` (iOS) or `2` (Android) based on the user agent. Konneva will use `0` with a neutral desktop user agent and verify. `[Captured from JS]`
- HTTP responses from this network included a `Via: HTTP/1.1 forward.http.proxy:3128` header, even when curl was told not to use a proxy. A transparent proxy may be present. HTTP is already cleartext; this is another reason for the explicit warning. `[Captured/Inference]`
- The HTTP probe to `connectivitycheck.gstatic.com/generate_204` returned `204`, so the probe path is not a reliable portal trigger on this session. Detection must also fetch the portal root and inspect its markers. `[Captured]`

## 3. Protocol questions and captured answers

| # | Question | Status | Answer / next step |
|---|---|---|---|
| 1 | Portal scheme | Captured | HTTP on port 8090; login is not HTTPS |
| 2 | Portal host / gateway | Captured, redacted | Private Wi-Fi gateway; use the profile’s configured host |
| 3 | Portal port | Captured | 8090 |
| 4 | Detection URL and redirect chain | Partial | `GET /` returns the login page; probe returned 204 via proxy; add portal-root marker detection |
| 5 | Login page path | Captured | `/` |
| 6 | Login request method/path | Captured | `POST /login.xml` |
| 7 | Content-Type | Captured | `application/x-www-form-urlencoded` |
| 8 | Form fields | Captured | `username`, `password`; body adds `mode`, `a`, `producttype`, optional `state` |
| 9 | Hidden fields / CSRF | Captured | None observed |
| 10 | Timestamp field/format | Captured | `a` = epoch milliseconds |
| 11 | `mode` / `producttype` | Captured | login `191`, logout `193`, live check `192`; web `producttype=0` |
| 12 | Cookies before login | Captured | None observed on `GET /` |
| 13 | Cookies after login | Captured | None observed on the fresh `LIVE` response |
| 14 | Success response | Captured | Fresh logout→login: HTTP 200 `text/xml`; `<status>LIVE</status>`; root `<requestresponse>` |
| 15 | Invalid-credential response | Captured (generic) | HTTP 200 `text/xml`; `<status>LOGIN</status>`; “Login failed. Invalid user name/password…”; captured with a nonexistent username, so a real account's wrong password is expected to use the same generic path |
| 16 | Maximum-login-limit response | **UNKNOWN** | Requires a safe test account or IT guidance |
| 17 | Data/usage-limit response | **N/A** | Owner confirmed on 2026-12-07 that this plan does not produce a data/usage-limit response |
| 18 | Expired-session behaviour | **UNKNOWN** | Live check uses `live?mode=192`; exact response pending. Do not use as keepalive |
| 19 | Session lifetime / idle timeout | **UNKNOWN** | Portal JS uses a 180-second live interval; actual server policy pending |
| 20 | User-agent sensitivity | Partial | JS sets producttype 0/1/2 by UA; desktop `0`; verify with test account |
| 21 | HTTPS certificate validity | Partial | Login portal is HTTP; user portal is advertised on 4443 but is not needed for login |
| 22 | Logout endpoint | Captured live | `POST /logout.xml`, `mode=193`; response `<status>LOGIN</status>`, `<message>You've signed out</message>` |
| 23 | Rate limit / lockout policy | **UNKNOWN** | Ask IT; never loop login attempts |
| 24 | OTP/voucher/SSO/terms step | Partial | `loginType='0'` credential flow; SSO code exists but is disabled; `CHALLENGE` status exists. v1 does not automate challenge/OTP |

## 4. Login request and classification

### 4.1 Request

```http
POST /login.xml HTTP/1.1
Host: <portal-host>:8090
Content-Type: application/x-www-form-urlencoded

mode=191&username=<urlencoded-username>&password=<urlencoded-password>&a=<epoch-milliseconds>&producttype=0
```

- One credential-bearing POST per login attempt.
- No redirects; no proxy; host must be the configured private portal host; port must be 8090.
- The `a` value comes from the injected clock (`now_ms`), not `SystemTime::now()` directly.
- If a previous response was `CHALLENGE`, v1 stops with `NeedsSetup`/unsupported; it does not automate OTP or challenge flows.

### 4.2 Classification

| Response | Result | State | Automatic retry? |
|---|---|---|---|
| XML `<status>LIVE</status>` | `Success` / `AlreadyAuthenticated` | `Connected` after independent probe | No |
| XML `<status>LOGIN</status>` | `InvalidCredentials` | `AuthFailed` | **Never** |
| XML `<status>CHALLENGE</status>` | `Unexpected` / unsupported challenge | `NeedsSetup` or `Error` | No |
| Missing/unknown `<status>` | `Unexpected` | `Error` | No automatic credential retry |
| Timeout/connect/5xx | `Transient` | `Backoff` | Bounded backoff |
| 3xx redirect | Security error | `Error` | No |

Use `<status>` for classification, not `<message>`. The message is for the user and may change between firmware/templates. An independent connectivity probe must confirm internet access after `LIVE`.

## 5. Detection

- Fetch the portal root (`GET /`) after a matched Wi-Fi profile is active.
- Match on the combination of:
  - page title “Sign in to access this network” (or equivalent),
  - `httpclient.js` / `cyberoamAjax.js` references,
  - `login.xml` and `mode=191` in the client script,
  - Sophos/Cyberoam branding or markers.
- Do not rely solely on the HTTP probe redirect: on this network the probe returned `204` even though the portal at `:8090` was present. The supervisor should treat “portal root reachable with Sophos markers” as `PortalIntercept`.
- The portal root is read-only detection; no credentials.

## 6. Guard rules

| Rule | Value |
|---|---|
| Scheme | `http` only (captured) |
| Host | exactly the configured private portal host, or the current private Wi-Fi gateway when `useGateway` is enabled; always a private IPv4 for HTTP |
| Port | 8090 |
| Login path | `/login.xml` |
| Detection path | `/` (GET only, no credentials) |
| Logout path | `/logout.xml` (optional; POST with no password) |
| Redirects | never followed; any host/port/scheme change aborts |
| Source | bound to the Wi-Fi IPv4; preflight TCP connect |
| Network | SSID + gateway must match; gateway-only only if SSID is unreadable |
| Proxy | disabled; note that a transparent proxy may still exist |
| TLS | not applicable to the HTTP login; no HTTPS downgrade |
| Body | max 256 KiB |
| Attempts | one credential-bearing POST per `login` |

**HTTP risk:** the portal sends the username and password in cleartext over the local network. The first-run wizard must require explicit acceptance, and the README/Help must say so plainly.

## 7. Fixtures

| File | Kind | Notes |
|---|---|---|
| `captured/login-page-reduced.html` | Reduced real capture | Fields, variables and request shape; vendor CSS/JS removed |
| `captured/headers-portal.txt` | Sanitized real headers | GET `/`; proxy/date redacted |
| `captured/login-request-template.txt` | Reconstructed request | From the real client JS; no credentials |
| `captured/login-response-live.xml` | **Captured** | Fresh logout→login; `status=LIVE`; no username stored |
| `captured/logout-response-login.xml` | **Captured** | Logout; `status=LOGIN`; message “You've signed out” |
| `captured/login-response-login.xml` | **Captured** generic invalid-credential response | `status=LOGIN`; nonexistent username + invalid password; no username stored |
| `captured/login-response-challenge.xml` | Inferred shape | `status=CHALLENGE`; v1 does not automate |

Synthetic fixtures remain under `synthetic/` and are not protocol truth.

## 8. Capture status

Completed:

- [x] Portal reachability and scheme/port.
- [x] Portal root HTML and client script references.
- [x] Login field names, body shape, timestamp field and mode/producttype values.
- [x] Response status semantics from the client JS.
- [x] Logout/live-check endpoints from the client JS.
- [x] One controlled logout returned `LOGIN`.
- [x] Exactly one fresh `POST /login.xml` returned `LIVE`; internet restored.
- [x] Exactly one invalid-credential POST returned the generic `LOGIN` message; no retry; internet unaffected.
- [x] No post-login cookies observed.
- [x] Reduced sanitized fixtures and sanitized headers.
- [x] No credentials stored in the repo or docs; no retry.

Still needed with a controlled test:

- [ ] Valid-account wrong-password confirmation (optional; the generic invalid-credential message is captured).
- [ ] Maximum-login-limit response.
- [x] Data/usage-limit response — **N/A** on the college plan (owner-confirmed 2026-12-07).
- [ ] Session expiry behaviour and live-check response.
- [ ] User-agent confirmation.
- [ ] Rate-limit/lockout policy.

## 9. Sign-off

| Field | Value |
|---|---|
| Captured by | OpenCode assistant on the user’s Omarchy/Hyprland session |
| Date | 2026-12-06 (success/logout) and 2026-12-07 (invalid credential) |
| Network | College Wi-Fi (SSID redacted) |
| Portal | Sophos/Cyberoam captive portal on private gateway:8090 |
| Credentials submitted | **One logout POST (no password), one fresh login POST, and one invalid-credential POST with a nonexistent username; none stored** |
| Test account | No dedicated account; logout/login used the owner's account and restored the session; invalid-credential used a nonexistent username |
| Policy | Automated login confirmed allowed by the project owner on 2026-12-07; no dedicated test account provided; distribution still open |
| Fixtures committed | Captured success, logout and generic invalid-credential shapes; reduced page/headers; inferred challenge shape |
| Reviewed by | Pending user review |
| Next step | Maximum-login-limit/expiry/user-agent checks if safe; then full provider support claim |

## 10. Open questions for IT / the college

- **Automated authentication:** **Allowed.** Confirmed by the project owner on 2026-12-07; automated login is already done in practice. No written policy reference was supplied.
- **Dedicated test account:** **None provided.** The controlled logout/login test used the owner's account and restored the session. Failure, limit and expiry tests still need explicit approval because they may lock that account.
- **Data/usage limit:** **N/A.** Owner confirmed on 2026-12-07 that this plan does not produce a data/usage-limit response.
- What is the session timeout and concurrent-session limit?
- Is there a documented rate limit or lockout policy?
- Is HTTPS planned for the captive portal?
- Will firmware/template upgrades change the login page or XML status values?

## 11. Safety rules

- One controlled logout, one fresh login POST and one invalid-credential POST were submitted; credentials were not stored and no retry was made. The session was restored and verified.
- Do not commit raw captures, HAR files, cookies, credentials or unredacted screenshots.
- One invalid-credential attempt is enough; never loop. The capture used a nonexistent username to avoid touching a real account.
- Do not use the portal’s live-check endpoint as a keepalive or session-timeout circumvention.
- Do not bypass the portal or access other networks.
