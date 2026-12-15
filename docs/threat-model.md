# Konneva threat model (draft)

**Status: draft.** This is the Phase 0/1 starting point. Revisit it when the provider, guard, vault and packaging are implemented.

## Scope

Konneva runs on a user’s desktop or Android device, reads the current Wi-Fi identity, detects a captive portal, and sends one profile’s credentials to the configured portal host. It intentionally stores credentials unencrypted in private per-user app data because the shared campus password is not treated as secret. On desktop it may reactivate the previously connected campus OS-saved Wi-Fi profile, but never overrides another connected network. It does not bypass the firewall, run a network listener, auto-update itself, or load third-party code.

## Assets

| Asset | Sensitivity | Where it lives |
|---|---|---|
| Portal username/password | Medium (shared campus login; plaintext by design) | Private plaintext `credentials.json` on desktop, private SharedPreferences on Android, process memory |
| Session cookies/tokens | High | In-memory HTTP client only; never persisted |
| SSID / gateway / local IP | Medium | Config, logs (optionally redacted) |
| Profile/provider config | Low/Medium | Config file |
| Logs | Low/Medium | Local app data; sanitized |
| Signing key / certificate | Critical | CI secret or hardware token; never repo |

## Trust boundaries

```text
UI webview ──IPC──► Rust supervisor ──► vault / Wi-Fi / provider / HTTP
                                              │
                                              ▼
                                      campus network / portal
```

- The UI is untrusted relative to the Rust core.
- The portal response is untrusted input.
- Same-user file access is trusted enough to store the shared campus login in plaintext with Unix `0700`/`0600` permissions; Windows relies on profile ACLs and Android disables backups.
- The OS network profile database is trusted for saved Wi-Fi activation; Konneva never creates profiles or reads Wi-Fi keys.
- The network is untrusted: any host can claim to be a portal.
- The app’s config/log/credential directory is user-writable; validate on load.

## Threats and mitigations

| Threat | Impact | Mitigation | Residual risk |
|---|---|---|---|
| Evil-twin AP with same SSID | Credential capture | SSID + gateway match; source binding; HTTP warning | Determined L2 attacker can impersonate the portal |
| Malicious portal page | Credential theft / phishing | Never render portal HTML; parse bounded responses; host pinning; no redirects | A compromised legitimate portal can capture credentials |
| HTTP portal | Eavesdropping | Explicit first-run warning; `uses_https` capability; no false claims | HTTP is inherently exposed |
| Wrong interface/proxy | Credentials sent to wrong host | `no_proxy`; local address binding; preflight TCP; guard abort | Routing edge cases |
| Evil redirect | Credentials to another host | Redirects disabled; guard aborts on scheme/host/port change | None if enforced |
| Credentials in logs | Account compromise | Redaction layer; sentinel test; no body logging | Unknown bugs |
| Credentials in local files | Account compromise | Dedicated private `credentials.json`; no password in config/logs/status; write-only UI; Unix `0600`/`0700`; Android backups disabled | Same-user attacker or backups can read the plaintext password — accepted trade-off |
| Legacy keyring migration | DoS or secret loss | Read once; plaintext read-back verified before deleting old entry; locked/missing leaves old entry and asks user to save once | OS keyring may still be broken |
| Reconnect overrides user Wi-Fi | Wrong network / privacy | Arm only after configured campus connection; exact SSID; fresh current-snapshot check immediately before saved-profile activation; disarm on any foreign/unknown/VPN network | Small race between check and OS activation remains; Android cannot force reconnect |
| Account lockout | User locked out | Zero retries on invalid credentials/session limit; single in-flight; one random 20–30 s delay per automatic attempt | Portal policy may still lock; no local hourly cap by design |
| Malicious update | Code execution | No auto-update; manual hashes; signing | Unsigned builds rely on user verification |
| Dynamic plugin | Code execution | No dynamic loading in v1 | Future providers must be compiled in |
| UI XSS → IPC abuse | Credential/state manipulation | CSP; no remote content; no `eval`; validated commands | Webview engine bugs |
| Crash dump contains secrets | Account compromise | Minimize credential lifetime; redacted Debug; avoid panics | OS dump policy is external |
| Dependency compromise | Code execution | Lockfiles; `cargo audit`/`cargo deny`; minimal deps | Upstream compromise |
| Local attacker reads logs/config | Privacy | Per-user permissions; no secrets; optional SSID redaction | Same-user attacker can read app data |
| Signed binary impersonation | Trust | Code signing; checksums; release notes | Signing key compromise |

## Credential lifecycle

```text
UI input
  → save_credentials IPC (password write-only)
  → plaintext vault save + read-back verification
  → supervisor load only when a portal is detected
  → guard (host/port/scheme/SSID/gateway/source)
  → provider.login (one credential-bearing request)
  → zeroize on drop
```

Rules:

- Credentials never touch config, logs, command lines, environment variables or URLs; they live only in the dedicated plaintext credential file or Android private preferences.
- The UI can write a password but never read it back.
- The provider sees credentials only through `login`, after the guard.
- Clearing credentials removes the plaintext entry and attempts legacy keyring cleanup.
- No credentials are sent to a foreign SSID, a different gateway, a public HTTP host, or a redirected host.
- Reconnection uses only OS-saved Wi-Fi profiles and never exports or reads Wi-Fi keys.

## Review checklist

- [ ] Every credential-bearing request passes the shared guard.
- [ ] A provider cannot weaken guard rules.
- [ ] Redirects are disabled and tested.
- [ ] Proxies are disabled and tested.
- [ ] Source binding and preflight TCP are tested with Ethernet + Wi-Fi.
- [ ] Sentinel credentials never appear in logs.
- [x] Credentials are isolated to the dedicated plaintext credential store, not config, logs or status IPC.
- [ ] Release review confirms the documented plaintext-storage risk and secure file permissions on each platform.
- [ ] Wi-Fi reconnect hardware test proves a foreign connected network is never overridden.
- [ ] No auto-update, credential telemetry, dynamic plugins or network listener.
- [x] Optional anonymous presence sends only a random install ID, platform and version; it is off-switchable in Settings.
- [ ] Signing key/certificate is outside the repo.
- [ ] Threat model updated before release.
