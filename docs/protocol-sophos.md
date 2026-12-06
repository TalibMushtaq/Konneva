# Sophos captive portal — protocol document

**Status: DRAFT — awaiting real capture.**
**Provider ID:** `sophos`
**Owner:** TBD
**Last updated:** 2026-12-06

> This document is the single source of truth for the Sophos provider. Do not implement parsing or request-building from guesses. Fill this from the college portal, then use the sanitized fixtures in `docs/fixtures/sophos/captured/` for tests.

## Confidence tags

| Tag | Meaning |
|---|---|
| `[Docs]` | Read in official documentation |
| `[Community]` | Found in a public sample/forum; plausible, must be verified |
| `[Inference]` | Engineering reasoning; not confirmed |
| `[Phase 0]` | Must be answered from the real college portal |

## 1. Known public behaviour (hypotheses)

- Sophos captive portals commonly make a **POST to `login.xml`** and return an **XML response** that tells the client whether login succeeded. `[Docs: Sophos KBA]`
- A widely copied community sample uses `http://<portal>:8090/login.xml` with form fields `mode=191`, `username`, `password`, `a=<epoch milliseconds>`, `producttype=0`, and parses `<message><![CDATA[...]]></message>` for messages such as “You have successfully logged in”, “The system could not log you on…”, “You have reached Maximum Login Limit.”, and “Your data transfer has been exceeded…”. `[Community]`
- Sophos **WAF authentication templates** use `httpd_username` / `httpd_password`; that is a different feature from the captive portal. Do not conflate them. `[Docs]`
- Custom captive-portal templates, firmware versions and per-college configuration can change the page, fields, paths or messages. `[Phase 0]`

**Do not treat any of the above as implemented truth.** The real portal wins.

## 2. Unknowns to answer

Fill every row. If something cannot be determined, write **UNKNOWN** and describe the fallback.

| # | Question | Answer | Evidence |
|---|---|---|---|
| 1 | Portal scheme (HTTP/HTTPS) | TBD |  |
| 2 | Portal host / gateway | TBD |  |
| 3 | Portal port | TBD |  |
| 4 | Detection URL and expected redirect chain | TBD |  |
| 5 | Login page path | TBD |  |
| 6 | Login request method and path | TBD |  |
| 7 | Content-Type of login request | TBD |  |
| 8 | Form field names (username/password/extra) | TBD |  |
| 9 | Hidden fields / CSRF token | TBD |  |
| 10 | Timestamp field name and format (`a`?) | TBD |  |
| 11 | `mode` / `producttype` values | TBD |  |
| 12 | Cookies set before login | TBD |  |
| 13 | Cookies set after login | TBD |  |
| 14 | Success response status / body shape | TBD |  |
| 15 | Invalid-password message | TBD |  |
| 16 | Maximum-login-limit message | TBD |  |
| 17 | Data/usage-limit message | TBD |  |
| 18 | Blocked/expired-session behaviour | TBD |  |
| 19 | Session lifetime / idle timeout | TBD |  |
| 20 | User-Agent sensitivity | TBD |  |
| 21 | HTTPS certificate validity | TBD |  |
| 22 | Logout endpoint (optional) | TBD |  |
| 23 | Rate limit / lockout policy | TBD |  |
| 24 | Any OTP/voucher/SSO/terms step | TBD |  |

## 3. Capture procedure

Read [`phase-0/README.md`](phase-0/README.md) first. Use a test account if possible; check the college policy.

### 3.1 Preparation

- [ ] Use a browser with DevTools (Chromium/Firefox).
- [ ] DevTools → Network: enable **Preserve log** and **Disable cache**.
- [ ] Clear existing cookies for the portal host.
- [ ] Have a notes file for dates, browser version, portal version and test account type.
- [ ] Export a HAR after the session (raw, stays outside git).
- [ ] Generate a sanitized summary: `scripts/har-report.py capture.har --out /tmp/konneva-har-report.md`.
- [ ] Do not save raw captures inside the repository; use `docs/fixtures/sophos/raw/` (gitignored) or a temp directory.

### 3.2 Capture the portal trigger

1. Disconnect and reconnect to the college Wi-Fi.
2. Open an HTTP (not HTTPS) URL such as `http://neverssl.com/` or the probe endpoint you plan to use.
3. Record the redirect chain: requested URL → status → `Location` → final portal URL.
4. Save the final landing page HTML (sanitized later) and a screenshot with no credentials visible.
5. Note whether the portal appears on HTTP only, HTTPS only, or both.

### 3.3 Capture the login page

1. Inspect the form: `action`, `method`, field names, hidden inputs, CSRF tokens, autocomplete hints.
2. Note any JavaScript that computes a field (timestamp, hash, device fingerprint).
3. Record whether the page is served over HTTPS and whether the certificate is valid.
4. Save the HTML; do not save browser autofill data.

### 3.4 Capture a successful login

1. Use the test account.
2. Submit the form once.
3. Record the request: method, path, headers (redact cookies/authorization), content type, body shape.
4. Record the response: status, headers, `Set-Cookie`, body.
5. Record the post-login redirect/success page.
6. Verify internet access independently (for example, a probe endpoint) and note it.

### 3.5 Capture failure behaviour (carefully)

- **Wrong password:** one deliberate attempt only. Record the exact message. Do not repeat automatically.
- **Maximum login limit:** if the test account allows it, capture the message; otherwise ask IT or mark UNKNOWN.
- **Data/usage limit:** if available, capture the message; otherwise mark UNKNOWN.
- **Expired session:** wait for a legitimate expiry or use a documented test method. Do not try to bypass the timeout.
- **Blocked account:** capture only if IT provides a safe test scenario; otherwise mark UNKNOWN.

### 3.6 Capture session and edge behaviour

- Record cookies and their expiry attributes.
- Record what happens after a Wi-Fi reconnect.
- Record what happens when the portal is unreachable (connection refused/timeout).
- Record whether the portal changes behaviour for desktop vs mobile user agents.
- Record whether HTTPS is enforced and whether a private CA is used.

## 4. Sanitization

Run the helper on each raw capture:

```bash
scripts/sanitize-fixtures.sh <raw-file> docs/fixtures/sophos/captured/<name>
```

Then **manually review** the output:

- [ ] No real username, password, email, student ID or name.
- [ ] No cookies, session IDs, CSRF tokens or Authorization headers.
- [ ] No MAC addresses, device names or public IPs.
- [ ] Portal IPs/hosts replaced with documentation ranges (`192.0.2.0/24`, `2001:db8::/32`) unless the exact private IP is needed for a parser test.
- [ ] Screenshots redacted.
- [ ] HAR files kept outside git; only sanitized excerpts committed.
- [ ] `scripts/check-no-secrets.sh` passes.

See [`fixtures/sophos/README.md`](fixtures/sophos/README.md) for naming and provenance.

## 5. Proposed protocol model (to confirm)

```text
Probe ──► Detect ──► (Portal) ──► Guard ──► Login ──► Classify ──► Verify probe
  │                                                                     │
  └──► Internet ──► Connected                              Connected ◄──┘
```

- **Detect** uses the probe observation only (final URL, status, headers, bounded body excerpt, markers). No credentials.
- **Login** may do a bounded GET to establish cookies/CSRF, then exactly one credential-bearing POST.
- **Classify** maps the response to a typed result; unknown response → `Unexpected`, never a raw body.
- **Verify** with an independent probe; a portal “success” message alone is not proof of internet.
- No retries, sleeps or unbounded loops inside the provider.

### Result mapping (to confirm)

| Portal result | Result | State | Automatic retry? |
|---|---|---|---|
| Success | `Success` | `Connected` after verify | No |
| Already logged in | `AlreadyAuthenticated` | `Connected` after verify | No |
| Wrong password | `InvalidCredentials` | `AuthFailed` | **Never** |
| Max login limit | `SessionLimitReached` | `AuthFailed` | **Never** |
| Data/usage limit | `AccountBlocked` | `AuthFailed` | **Never** |
| Timeout/connect/5xx | `Transient` | `Backoff` | Bounded backoff |
| Unknown XML/HTML | `Unexpected` | `Error` | No automatic credential retry |
| Redirect to foreign host | Security error | `Error` | No |

## 6. Guard rules (proposed)

| Rule | Value |
|---|---|
| Scheme | `http` (default) or `https` if Phase 0 proves it |
| Host | exactly the configured `portalHost`; must be private IPv4 for HTTP |
| Port | exactly the configured `portalPort` |
| Path | login path from Phase 0; detection paths are read-only |
| Redirects | never followed; host/port/scheme change aborts |
| Source | bound to the Wi-Fi IPv4; preflight TCP connect |
| Network | SSID + gateway must match; gateway-only only if SSID is unreadable |
| Proxy | disabled |
| TLS | strict validation; no skip option |
| Body | max 256 KiB |
| Attempts | one credential-bearing POST per `login` |

## 7. Fixture map

| Fixture | Purpose |
|---|---|
| `detect-portal.html` | Detection match |
| `detect-clean.html` | No-portal/clean response |
| `login-success.xml` | Success mapping |
| `login-invalid.xml` | Invalid credentials |
| `login-session-limit.xml` | Session limit |
| `login-data-limit.xml` | Data/usage limit |
| `login-unexpected.html` | Unexpected HTML |
| `login-expired.html` | Expired session |
| `headers-*.txt` | Redirect/cookie headers (sanitized) |

Synthetic versions live in `docs/fixtures/sophos/synthetic/`; real sanitized versions go in `captured/`.

## 8. Sign-off

| Field | Value |
|---|---|
| Captured by | TBD |
| Date | TBD |
| College / network | TBD |
| Portal product/version | TBD |
| Browser / DevTools version | TBD |
| Test account type | TBD |
| Reviewed by | TBD |
| Fixtures committed | TBD |

## 9. Open questions for IT / the college

- Is automated authentication permitted by the acceptable-use policy?
- Is there a test account that will not lock a real student account?
- Is there a documented session timeout or concurrent-session limit?
- Is the portal expected to change (firmware upgrades, template changes)?
- Is HTTPS available, and is the certificate from a public CA?
- Is there a rate limit or account lockout policy we should respect?

## 10. Safety rules

- Capture read-only; do not attempt to bypass the portal or access other networks.
- Do not commit raw captures, HAR files, cookies, credentials or unredacted screenshots.
- One wrong-password attempt is enough to learn the failure message; never loop.
- If a step could lock an account or disrupt other users, stop and ask IT.
