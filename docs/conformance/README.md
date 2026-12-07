# Conformance scenarios

Shared, platform-neutral scenarios that every Konneva state machine must pass. They are also intended to be shared with the future Android companion app.

**Status: the Rust runner and the first shared scenarios exist.** Run them with:

```bash
cd src-tauri
cargo test -p konneva-state --test conformance
```

The future Android app should replay the same JSON files against its own reducer.

## Purpose

Conformance tests catch divergence between implementations:

- desktop Rust reducer;
- future Android Kotlin reducer;
- any future reimplementation.

They describe a sequence of events and the expected final state/effects, without depending on OS code, HTTP, or a real portal.

## Format

```json
{
  "name": "invalid-credentials-never-retries",
  "provider": "sophos",
  "profile": {
    "id": "college",
    "ssid": "COLLEGE_SSID",
    "portalHost": "192.0.2.1",
    "portalPort": 8090,
    "scheme": "http"
  },
  "hasCredentials": true,
  "events": [
    { "type": "WifiAvailable", "ssid": "COLLEGE_SSID", "gateway": "192.0.2.1" },
    { "type": "ProbeResult", "result": "PortalIntercept" },
    { "type": "LoginResult", "result": "InvalidCredentials" },
    { "type": "RetryTimerFired" }
  ],
  "expect": {
    "finalState": "AuthFailed",
    "loginEffectsEmitted": 1,
    "credentialRequests": 0
  }
}
```

## Rules

- No real credentials, cookies, portal URLs or personal data.
- Use documentation IP ranges.
- A scenario must be deterministic: inject the clock, no sleeps, no real network.
- Expected effects are counted, not guessed.
- A new provider may add provider-specific scenarios, but the core scenarios stay provider-neutral.
- A failing scenario is a real divergence; fix the code or explicitly document why the scenario is wrong.

## Current scenarios

- `internet-no-login.json` — internet already available → no login.
- `portal-success.json` — portal detected → one login → success.
- `invalid-credentials-never-retries.json` — invalid credentials → no automatic retry.
- `session-limit-never-retries.json` — session limit → no automatic retry.
- `foreign-ssid-no-credentials.json` — foreign SSID → no probe or login.
- `transient-backoff-then-probe.json` — transient failure → bounded backoff → probe.
- `invalid-then-user-retry.json` — user action allows exactly one more attempt.
- `stop-cancels-and-blocks.json` — stopped → no probes or logins.
- `profile-switch-cancels-login.json` — switch profiles mid-login → cancel and probe the new profile.
- `gateway-mismatch-no-credentials.json` — SSID matches but gateway differs → `NeedsSetup`, no probe/login.
- `unreadable-ssid-gateway-match.json` — hidden SSID + matching gateway → probe with a warning.
- `session-expiry-recovery.json` — periodic `ProbeTimerFired` → portal → one login → connected.
- `missing-provider-needs-setup.json` — profile's provider is not compiled in → `NeedsSetup`, no auto-pick.
- `vpn-active-no-credentials.json` — VPN/WireGuard active → `NeedsSetup`, no probe/login.
- `preflight-failed-needs-setup.json` — portal unreachable over Wi-Fi → `NeedsSetup`, no credentials.

## Still to add

- Two compiled-in providers match the same portal → `NeedsSetup`, no auto-pick (covered by a provider-API unit test for now).
- Keyring locked → `NeedsSetup`, no loop (covered by a reducer unit test).
