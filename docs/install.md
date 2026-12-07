# Install Konneva

> **Status: pre-release.** The packaging config and release workflow exist, but
> no public signed release has been published yet. Use these instructions for a
> local test build. A release not marked “signed” is an unsigned pilot.

## Windows 11

1. Download the NSIS `.exe` from the release and the matching `SHA256SUMS.txt`.
2. Verify the hash in PowerShell:
   ```powershell
   Get-FileHash .\Konneva_0.1.0_x64-setup.exe -Algorithm SHA256
   ```
   Compare it with the release checksum.
3. Run the installer. It is per-user and does **not** require administrator
   rights. The default location is under `%LOCALAPPDATA%`.
4. If WebView2 is missing, the installer downloads the Microsoft bootstrapper.
5. SmartScreen: the first Windows distribution is an **unsigned pilot**, so
   “Windows protected your PC” is expected. Only continue for a
   checksum-matching build you trust. Do not disable SmartScreen. OV code signing
   is the replacement path; see [`unsigned-pilot.md`](unsigned-pilot.md).
6. Start at login is opt-in in Konneva → Settings (or the setup wizard); the
   installer does not add a startup entry by itself.

Uninstall from **Settings → Apps → Konneva**. If you enabled “Start at login”,
turn it off in Konneva first so the HKCU Run value is removed; otherwise remove
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Konneva` manually.

## Arch / Omarchy 4

AUR (once published):

```bash
yay -S konneva
# or: paru -S konneva
```

Local PKGBUILD:

```bash
cd packaging/linux
makepkg -si
```

The package installs `/usr/bin/konneva`, `/usr/share/applications/konneva.desktop`
and the hicolor icons. Runtime dependencies: WebKitGTK 4.1, GTK 3, librsvg.

`konneva` opens the dashboard; `konneva --autostart` starts minimized to the
tray. If your Hyprland session does not honour XDG autostart, add the snippet
shown in Help (`exec-once = /usr/bin/konneva --autostart`).

## Ubuntu LTS

```bash
sudo apt install ./konneva_0.1.0_amd64.deb
```

The package is per-machine because `.deb` installation uses system paths.
Start it from the application menu or run `konneva`.

## Fedora

```bash
sudo dnf install ./konneva-0.1.0-1.x86_64.rpm
```

Start it from the application menu or run `konneva`.

## Prerequisites (Linux)

- WebKitGTK 4.1 and GTK 3
- NetworkManager (`nmcli`) for the initial Wi-Fi backend
- A Secret Service provider (GNOME Keyring or KWallet) for stored credentials;
  session-only mode works without one
- A StatusNotifier/AppIndicator host for the tray. GNOME needs the AppIndicator
  extension. Without a tray, keep the dashboard window open.

## No auto-update

v1 does not auto-update. To update, download the new artifact, verify its
SHA-256, install it over the old version, and keep the previous artifact for
rollback.

## Uninstall

See [`uninstall.md`](uninstall.md).
