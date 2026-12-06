# Phase 0 — portal discovery

**Status: in progress.** The offline scaffolding exists; the real portal has not been captured yet.

Phase 0 answers the questions the implementation must not guess: what the Sophos portal actually does on the college network, and which parts must remain configurable.

## Deliverables

| Deliverable | File | Status |
|---|---|---|
| Protocol document | [`../protocol-sophos.md`](../protocol-sophos.md) | Draft — needs real answers |
| Sanitized fixtures | [`../fixtures/sophos/`](../fixtures/sophos/) | Synthetic only |
| Capture notes | this file + protocol doc | Started |
| Mock portal | [`../../tools/mock-portal/`](../../tools/mock-portal/) | Runnable |
| HAR report generator | [`../../scripts/har-report.py`](../../scripts/har-report.py) | Available |
| Sanitization helper | [`../../scripts/sanitize-fixtures.sh`](../../scripts/sanitize-fixtures.sh) | Available |
| Secret scan | [`../../scripts/check-no-secrets.sh`](../../scripts/check-no-secrets.sh) | Available |

## What can be done offline

- Read the protocol template and capture procedure.
- Run the synthetic mock portal and understand the expected shape.
- Review the guard rules and result mapping.
- Prepare a capture kit and a test account request.
- Sanitize and add synthetic fixtures to the repository.

## What needs the college network

- The real redirect chain and portal URL.
- The real login page and form fields.
- The real success/failure messages.
- Session expiry behaviour.
- HTTPS/certificate behaviour.
- User-agent sensitivity.
- Rate limits and lockout policy.

**Do not implement the Sophos provider from guesses.** Fill the protocol document first.

## Capture kit

- A laptop you are allowed to use on the college Wi-Fi.
- A browser with DevTools (Chromium or Firefox).
- A test account, if IT can provide one.
- A notes file for dates, browser version, portal version and test-account type.
- A temp directory outside the repo for raw captures, e.g. `~/konneva-capture-2026-12-06/`.
- The HAR report generator, sanitization helper and secret scan.

## Step-by-step

1. **Ask first.** Check the acceptable-use policy and ask IT whether automated login and a test account are allowed.
2. **Prepare DevTools.** Network tab → Preserve log + Disable cache; clear portal cookies.
3. **Trigger the portal.** Disconnect/reconnect Wi-Fi, open an HTTP URL, record the redirect chain.
4. **Capture the login page.** Form action, method, fields, hidden inputs, CSRF, JS-computed fields.
5. **Capture one successful login.** Request + response + cookies + post-login page; verify internet independently.
6. **Capture failures carefully.** One wrong-password attempt; session limit/data limit only if safe; expired session only through a legitimate expiry.
7. **Record edge behaviour.** Reconnect, portal unreachable, HTTPS/cert, user-agent differences.
8. **Generate a sanitized HAR report.** `scripts/har-report.py capture.har --out /tmp/konneva-har-report.md`. Use it to fill the protocol table; do not commit the raw HAR.
9. **Sanitize fixtures.** Run the helper, then manually review; remove credentials, cookies, tokens, MACs, personal data and public IPs.
10. **Add fixtures.** Put sanitized files in `docs/fixtures/sophos/captured/` and update the provenance table.
11. **Fill the protocol doc.** Answer every row in §2 or mark UNKNOWN with a fallback.
12. **Run the secret scan.** `scripts/check-no-secrets.sh`.
13. **Commit only sanitized material.**

## Raw capture policy

Raw captures may contain credentials, cookies, session IDs, MAC addresses and personal data. They are **not** committed.

- Keep raw files in `docs/fixtures/sophos/raw/` (gitignored) or a temp directory.
- Never commit `.har` files.
- Redact screenshots before adding them to the repo.
- When in doubt, leave it out and describe the observation in prose.

## Synthetic mock portal

The mock portal is for local development only. It serves synthetic fixtures and is **not** a claim about the real Sophos portal.

```bash
tools/mock-portal/run.sh
# open http://127.0.0.1:8090/
# synthetic credentials: student / correct-horse
```

Use it to exercise the expected flow while the real capture is pending. Do not use it as evidence that the provider works.

## Definition of done

- [ ] Every row in `protocol-sophos.md` §2 answered or marked UNKNOWN with a fallback.
- [ ] Detection, login, success, invalid, session limit, data limit, expired and unexpected fixtures captured/sanitized.
- [ ] Redirect chain, cookies, timestamps and field names documented.
- [ ] Guard rules confirmed or tightened.
- [ ] Fixture provenance table filled.
- [ ] `scripts/check-no-secrets.sh` passes.
- [ ] A second person can read the protocol doc and implement the provider without asking questions.
