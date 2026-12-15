# Uninstall Konneva

## Windows 11

1. Open Konneva → Settings and turn off **Start at login** if it is enabled.
2. Open **Settings → Apps → Installed apps → Konneva → Uninstall**.
3. Confirm no leftover startup value:
   ```powershell
   reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v Konneva
   ```
   If it still exists:
   ```powershell
   reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v Konneva
   ```
4. Optional cleanup:
   - `%APPDATA%\Konneva\config.json`
   - `%LOCALAPPDATA%\Konneva\credentials.json` (plaintext saved login)
   - `%LOCALAPPDATA%\Konneva\logs\`
   - Any legacy Windows Credential Manager entries under service `dev.konneva.credentials`

## Arch / Omarchy

```bash
sudo pacman -Rns konneva
```

The package does not install an autostart entry; the app creates
`~/.config/autostart/konneva.desktop` only when you enable the setting. Remove it
if it remains:

```bash
rm -f ~/.config/autostart/konneva.desktop
```

## Ubuntu

```bash
sudo apt remove konneva
sudo apt autoremove
rm -f ~/.config/autostart/konneva.desktop
```

## Fedora

```bash
sudo dnf remove konneva
rm -f ~/.config/autostart/konneva.desktop
```

## Credentials and local data

- Plaintext credentials: `~/.local/share/konneva/credentials.json` on Linux
  and `%LOCALAPPDATA%\Konneva\credentials.json` on Windows. **This file contains
  the password unencrypted**; delete it if you want to remove the saved login.
- Legacy OS keyring: remove entries under service `dev.konneva.credentials`
  if an old migration left one behind.
- Config: `~/.config/konneva/config.json`
- Logs: `~/.local/share/konneva/logs/`
- Android: clear app storage or uninstall the app to remove its private
  SharedPreferences (backups are disabled).

Never share a credentials file, config or log without checking it for your
SSID, username, password or other local network details.
