# Sophos fixtures

This directory holds sanitized and synthetic fixtures for the Sophos provider. **No real credentials, cookies, tokens or personal data belong here.**

## Layout

```text
docs/fixtures/sophos/
├── synthetic/     Hand-written shapes for the mock server; not protocol truth
├── captured/      Sanitized real captures; the evidence used by tests
└── raw/           Ignored by git; raw captures for local sanitization only
```

`raw/` is in `.gitignore`. If it does not exist, create it locally when capturing.

## Naming

Use lowercase, hyphenated names that describe the scenario:

```text
detect-portal.html
detect-clean.html
login-page.html
login-success.xml
login-invalid.xml
login-session-limit.xml
login-data-limit.xml
login-expired.html
login-unexpected.html
headers-success.txt
headers-redirect.txt
```

Add a date suffix only when two captures of the same scenario differ:

```text
login-success-2026-12-06.xml
```

## Provenance table

Every captured fixture must have a row. Synthetic fixtures are listed separately and marked synthetic.

| File | Source | Date | Sanitized by | Notes |
|---|---|---|---|---|
| `synthetic/detect-portal.html` | Hand-written | 2026-12-06 | n/a | Mock server only; not real |
| `synthetic/login-success.xml` | Hand-written | 2026-12-06 | n/a | Mock server only; not real |
| `captured/login-page-reduced.html` | Real `GET /`, reduced/sanitized | 2026-12-06 | OpenCode + user review pending | No credentials submitted; vendor CSS/JS removed |
| `captured/headers-portal.txt` | Real `GET /` headers, sanitized | 2026-12-06 | OpenCode | Proxy/date redacted; no cookies observed |
| `captured/login-request-template.txt` | Reconstructed from real client JS | 2026-12-06 | OpenCode | No credentials; request shape only |
| `captured/login-response-live.xml` | **Captured** fresh logout→login POST | 2026-12-06 | OpenCode | `status=LIVE`; no username stored; no cookies |
| `captured/logout-response-login.xml` | **Captured** logout POST | 2026-12-06 | OpenCode | `status=LOGIN`; message “You've signed out”; no username/cookies |
| `captured/login-response-login.xml` | **Captured** invalid-credential POST | 2026-12-07 | OpenCode | `status=LOGIN`; nonexistent username + invalid password; generic message; no username/cookies stored |
| `captured/login-response-challenge.xml` | **Inferred** from real client JS | 2026-12-06 | OpenCode | `status=CHALLENGE`; v1 does not automate |

## Sanitization rules

- Replace usernames with `REDACTED_USERNAME` or a synthetic student ID.
- Replace passwords with `REDACTED_PASSWORD`.
- Remove cookies, session IDs, CSRF tokens and Authorization headers.
- Remove MAC addresses, device names, real names, emails and student IDs.
- Replace real portal/public IPs with documentation ranges:
  - IPv4: `192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24`
  - IPv6: `2001:db8::/32`
- Keep the structure that the parser needs: element names, status codes, message text shape, content types.
- Do not “beautify” the response so much that it no longer resembles the capture; note any structural edits.
- Redact screenshots before committing.

Run:

```bash
scripts/sanitize-fixtures.sh <raw-file> docs/fixtures/sophos/captured/<name>
```

Then review the output manually. The script is a helper, not a guarantee.

## Adding a fixture

1. Capture raw outside the repo or in `raw/`.
2. Sanitize into `captured/`.
3. Review the diff and the checklist above.
4. Add a provenance row.
5. Add or update a test scenario.
6. Run `scripts/check-no-secrets.sh`.
7. Commit only the sanitized file and the provenance row.

## Synthetic fixtures

Synthetic files exist so the mock portal and early tests have a shape to run against. They are **not** evidence about the real Sophos portal. Do not copy their field names or messages into the provider without Phase 0 confirmation.
