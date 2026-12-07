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
   - `%LOCALAPPDATA%\Konneva\logs\`
   - Windows Credential Manager entries under service `dev.konneva.credentials`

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

- Remove stored credentials from the OS keyring (service
  `dev.konneva.credentials`) if the uninstaller does not do it.
- Config: `~/.config/konneva/config.json`
- Logs: `~/.local/share/konneva/logs/`
- Session-only credentials disappear automatically when the app exits.

Never share a config or log without checking it for your SSID or other local
network details.
