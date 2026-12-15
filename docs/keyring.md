# Credential storage

Konneva intentionally stores the saved campus username and password **unencrypted** in its private per-user app-data directory. The shared campus password is not treated as a secret, and saving it locally means users do not need to unlock an OS keyring after a restart.

## Current backend

| Platform | Store | Backend name |
|---|---|---|
| Windows | `%LOCALAPPDATA%\Konneva\credentials.json` | `plaintext-file` |
| Linux | `~/.local/share/konneva/credentials.json` | `plaintext-file` |
| Android | Private `SharedPreferences` key `password` | private app storage |

The desktop file is readable JSON with `username` and `password` fields. Writes are atomic and verified by reading the file back. On Unix, the directory is `0700` and the file is `0600`. Windows relies on the current user’s profile ACLs. Android has `allowBackup="false"` in the manifest and excludes the credentials from cloud backup.

The password remains **write-only in the app UI and IPC**: status, profiles, logs, redacted debug output and presence heartbeats never include it.

## One-time migration

Older releases used Windows Credential Manager / Linux Secret Service, and Android used AndroidKeyStore AES/GCM.

- Desktop startup reads each legacy keyring entry once when the plaintext entry is missing. It writes the plaintext file, verifies read-back, then deletes the old keyring entry.
- If the keyring is locked, unavailable or invalid, the old entry is left untouched and the app asks the user to save credentials once. There is no migration loop.
- Android decrypts the old `password.iv`/`password.value` preference once, writes the plaintext `password` key, verifies the value, removes the legacy preferences and deletes the old AndroidKeyStore alias.
- **Clear credentials** removes the plaintext entry and records that it was cleared so it cannot be re-imported. If the legacy keyring is locked or unavailable, Konneva retries removal of the legacy copy on a later launch.

The legacy keyring crates remain linked only for migration and cleanup. CI still checks `scripts/check-vault-stores.sh` to ensure only the explicit Secret Service and Windows stores are linked.

## Security trade-off

Plaintext storage is readable by any process or person with access to the user’s files. Do not assume the file is protected by encryption. File permissions reduce cross-user exposure but do not protect against a compromised same-user session, backups or roaming profiles.

Never include `credentials.json` or Android app data in support bundles, logs or issue reports. Clearing credentials from Settings is the supported removal path; uninstall instructions are in [`uninstall.md`](uninstall.md).

## Diagnostics

`CredentialVault::diagnostics()` still exposes a safe snapshot:

```text
KeyringDiagnostics {
  backend,        // plaintext-file
  status,         // Ok / Locked / Unavailable / Error
  dbus_name,      // None for plaintext storage
  detail,         // "credentials are stored unencrypted on this device"
}
```

The Settings screen shows this warning and the backend name. A legacy OS keyring is no longer tested at startup and there is no keyring unlock prompt.

## Automated checks

```bash
src-tauri$ cargo test -p konneva-vault
```

Tests cover plaintext round-trip, literal password presence, file/directory permissions, corrupt-file handling, read-back verification and the legacy session-vault no-disk guard. The historical keyring tests remain ignored by default and apply only to migration artifacts.
