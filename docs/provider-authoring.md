# Provider authoring

A provider teaches Konneva how to detect and log in to one captive-portal type. Sophos is the first provider. Providers are compiled in; Konneva does **not** load third-party provider code at runtime.

## Contract

Implement `konneva_provider_api::PortalProvider`:

| Method | Contract |
|---|---|
| `id` | Stable lowercase ID, unique in the registry (`sophos`) |
| `display_name` | User-facing name |
| `capabilities` | Logout, session-expiry/limit reporting, extra fields, HTTPS |
| `detect` | Pure decision from `ProbeObservation`; never sends credentials |
| `validate_config` | Reject unsafe or invalid config before save |
| `settings_schema` | Fields the UI renders; backend validates again |
| `guard_rules` | Tighten the hard-coded guard; never weaken it |
| `login` | One attempt; at most one credential-bearing request; no retries/sleeps/body logging |
| `logout` | Optional; `Unsupported` unless proven |

Providers receive `LoginContext` and `&Credentials` only after the guard passes. The `LoginContext` HTTP handle is `Arc<dyn PortalHttp>`; the core implements it with the guarded client in `konneva-net`, which refuses redirects, proxies, public HTTP hosts, non-allowlisted schemes/hosts/ports/paths and credential-bearing query strings. Providers never touch the vault, UI or global logger.

## Hard rules

1. **One attempt.** `login` may do a bounded GET for cookies/CSRF, then exactly one credential-bearing POST. Retries and backoff belong to the reducer.
2. **No sleeps or hidden loops.** The contract tests time the call and inspect request counts.
3. **No body logging.** Never log request/response bodies, cookies, Authorization headers or full URLs with query values.
4. **Typed outcomes.** Map every response to `LoginResult`; unknown responses become `Unexpected(SafeMsg)`, never a raw body.
5. **Guard rules may tighten, never weaken.** The central guard is the final authority.
6. **No vendor assumptions without a capture.** Add a provider only with a Phase 0-style protocol document, sanitized fixtures, contract tests and a live test.
7. **No dynamic loading.** Providers are compiled into the binary.

## Before writing code

- Fill `docs/protocol-sophos.md` (or the provider’s equivalent) from a real capture.
- Add sanitized fixtures under `docs/fixtures/<provider>/captured/`.
- Define the detect markers, login path, request fields, response mapping and guard rules.
- Write the provider contract scenarios first.

## Adding a provider

1. Create `src-tauri/crates/konneva-provider-<name>`.
2. Depend on `konneva-provider-api` and `konneva-types`; do not depend on Tauri, the vault or the UI.
3. Implement `PortalProvider`.
4. Register it in the compiled-in registry (added with the app shell).
5. Run the shared contract suite against its fixtures:
   - `konneva_testkit::run_single_login_contract` asserts one credential-bearing POST and that `guard_rules` do not weaken the hard rules.
   - `GuardRules::hard_rule_violations` is also callable directly in a unit test.
   - Add provider-specific fixture tests for every response class in `docs/protocol-<provider>.md`.
6. Add conformance scenarios if the provider changes shared behaviour.
7. Run a live test on that network and add a `docs/device-test-log.md` row.
8. Only then list it as supported in the README.

## Fixtures

- Synthetic fixtures are for the mock server; they are not protocol truth.
- Captured fixtures are sanitized real responses.
- Use documentation IP ranges and placeholders.
- Never commit raw HAR files, cookies or credentials.
