# Synthetic mock portal

A tiny Python 3 standard-library server that serves synthetic Sophos-like fixtures for local development.

> **This is not a real Sophos portal.** It does not prove anything about the college network, the real protocol, or provider correctness. Phase 0 capture is still mandatory.

## Run

```bash
tools/mock-portal/run.sh
# or:
python3 tools/mock-portal/mock_portal.py --port 8090
```

Open <http://127.0.0.1:8090/>.

Synthetic credentials:

- Username: `student`
- Password: `correct-horse`

Control users (any password):

- `limit` → maximum login limit response
- `data` → data/usage limit response
- `unexpected` → unexpected HTML instead of XML
- `expired` → expired-session page

## Endpoints

| Method | Path | Purpose |
|---|---|---|
| GET | `/` | Synthetic portal detection page |
| GET | `/login` | Synthetic login form |
| POST | `/login.xml` | Synthetic login response |
| POST | `/login` | Same as `/login.xml` |
| GET | `/clean` | Clean/no-portal page |
| GET | `/expired` | Expired-session page |
| GET | `/unexpected` | Unexpected HTML |
| GET | `/redirect-portal` | 302 to `/login` |
| GET | `/redirect-foreign` | 302 to a documentation IP |
| GET | `/health` | JSON health check |

## Options

```text
--host 127.0.0.1       bind address (loopback by default)
--port 8090            bind port
--fixture-dir PATH     synthetic fixture directory
--success-user NAME    default: student
--success-password PW  default: correct-horse
--delay-ms N           artificial response delay for timeout tests
```

## Safety

- Binds to loopback by default; do not expose it to the campus network.
- Logs method/path/status only; it does not log request bodies.
- It has no real credentials and no real portal data.
- Do not copy its field names or messages into the provider without Phase 0 confirmation.

## Adding a response

1. Add a synthetic file under `docs/fixtures/sophos/synthetic/`.
2. Add a route or control user in `mock_portal.py`.
3. Keep it clearly marked synthetic.
4. Update this README.
