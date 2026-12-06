# Scripts

| Script | Purpose |
|---|---|
| `har-report.py` | Turn a browser HAR into a Markdown summary of methods, URLs, statuses, field names, cookie names and redirects. Values are redacted; bodies are not printed. |
| `sanitize-fixtures.sh` | Copy a raw capture into a sanitized fixture, replacing common secret/identifier patterns. Manual review is still required. |
| `check-no-secrets.sh` | Heuristic scan for common token formats, private keys, HAR files and raw-capture artifacts. |
| `check-core-deps.sh` | Fails if a pure Rust core crate gains a Tauri/keyring/Windows/zbus/reqwest/tokio dependency. |

## Report on a HAR

```bash
scripts/har-report.py ~/konneva-capture/capture.har --out /tmp/konneva-har-report.md
```

The report lists request methods, scheme/host/path, status codes, content types, request field names, cookie names and redirect targets. It does **not** print header values, query values, cookie values, request/response bodies or credentials.

Review the report before committing: the host and path are still present, and a path can occasionally contain a token.

## Sanitize a capture

```bash
scripts/sanitize-fixtures.sh ~/konneva-capture/login-success.xml \
  docs/fixtures/sophos/captured/login-success.xml
```

Then:

1. Review the diff manually.
2. Check against `docs/fixtures/sophos/README.md`.
3. Add a provenance row.
4. Run `scripts/check-no-secrets.sh`.
5. Commit only the sanitized file.

## Secret scan

```bash
scripts/check-no-secrets.sh
```

The scan is a safety net, not proof. It does not replace review.
