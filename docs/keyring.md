# Keyring and credential storage

Konneva never stores credentials in a plaintext file.

## Backends

| Platform | Backend | Store name |
|---|---|---|
| Windows | Windows Credential Manager | `windows-credential-manager` |
| Linux | Secret Service (GNOME Keyring / KWallet) | `secret-service` |
| Fallback | Memory only, this session | `session-memory` |

The store is selected explicitly at startup. There is no mock store and no
plaintext fallback. CI runs `scripts/check-vault-stores.sh` to prove the
release dependency tree still contains only the explicit stores.

## Saves are verified

`save()` writes the entry, reads it back, and compares both fields. A save is
not reported as successful until the read-back matches. A failed read-back
deletes the entry and returns `ReadBackFailed`.

## Session-only mode

If the OS keyring is locked or unavailable, the user can choose “this session
only”. Credentials then live in `SessionVault`, an in-memory map:

- no file I/O, no serialization to disk;
- the password must be entered again after the app restarts;
- the app must show a visible `session-memory` indicator.

The source-level test `session_vault_source_has_no_disk_io` guards this
fallback against gaining `std::fs`/file APIs during a refactor.

## Locked or missing keyring

- Linux: before each operation the vault reads the default Secret Service
  collection’s `Locked` property. A locked collection returns `VaultStatus::Locked`
  instead of silently auto-unlocking and opening a desktop prompt.
- Missing Secret Service returns `VaultStatus::Unavailable`.
- Neither state is retried automatically. The UI must show the status and a
  single manual **Retry keyring** action, which calls the backend `retry()`
  once and displays the result.

## Diagnostics

`CredentialVault::diagnostics()` and `OsKeyringVault::diagnose()` return:

```text
KeyringDiagnostics {
  backend,        // secret-service / windows-credential-manager / session-memory
  status,         // Ok / Locked / Unavailable / Error
  dbus_name,      // org.freedesktop.secrets on Linux
  detail,         // safe error text, never a secret
}
```

The dashboard keyring banner will consume this in Phase 5.

## Omarchy / Hyprland troubleshooting

```bash
# Is the Secret Service on the session bus?
busctl --user status org.freedesktop.secrets

# Is the daemon running?
systemctl --user status gnome-keyring-daemon

# Which collection is the default, and is it locked?
gdbus call --session --dest org.freedesktop.secrets \
  --object-path /org/freedesktop/secrets \
  --method org.freedesktop.Secret.Service.ReadAlias default
gdbus call --session --dest org.freedesktop.secrets \
  --object-path /org/freedesktop/secrets/collection/Default_5fkeyring \
  --method org.freedesktop.DBus.Properties.Get \
  org.freedesktop.Secret.Collection Locked
```

Omarchy may need GNOME Keyring (or another Secret Service provider) started at
login. Do not start a second daemon for every app launch; diagnose the existing
session bus first.

## Automated session checks

```bash
scripts/test-keyring-sessions.sh
```

The script creates a disposable D-Bus session, temporary `HOME`/`XDG_RUNTIME_DIR`
and its own `gnome-keyring-daemon`. It checks the missing service, locked
collection and deleted/recreated keyring paths without touching the real login
keyring.

## Evidence

| Date | Scenario | Result |
|---|---|---|
| 2026-12-06 | Normal Omarchy keyring round-trip | PASS |
| 2026-12-07 | Locked collection in a private D-Bus session | PASS (`Locked`, no auto-unlock, no loop) |
| 2026-12-07 | Missing Secret Service bus | PASS (`Unavailable`, immediate) |
| 2026-12-07 | Recreated/orphaned keyring | PASS (old entry gone; re-save works; no loop) |
| Pending | Windows Credential Manager | Needs Windows hardware |
