# Install Konneva

> **Status: pre-release.** The current Windows/Linux artifact is the unsigned
> `0.2.3` pilot: <https://konneva.dartalib.tech> or the
> [GitHub release](https://github.com/TalibMushtaq/Konneva/releases/tag/v0.2.3).
> There is no signed public release yet. A release not marked “signed” is an
> unsigned pilot; use these instructions for a local test build too.

## Windows 11

1. Download the NSIS `.exe` from the release and the matching `SHA256SUMS.txt`.
2. Verify the hash in PowerShell:
   ```powershell
   Get-FileHash .\Konneva_0.2.3_x64-setup.exe -Algorithm SHA256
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
7. On first launch Konneva opens as a compact widget at the bottom-right of the
   work area, above the taskbar. Use the expand icon for the dashboard and the
   chevron to hide it to the tray.

Uninstall from **Settings → Apps → Konneva**. If you enabled “Start at login”,
turn it off in Konneva first so the HKCU Run value is removed; otherwise remove
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Konneva` manually.

## Omarchy 4 / Arch

A ready-built package is attached to each release. AUR submission is paused
until an AUR account is available, so install the direct package:

```bash
# Download konneva-0.2.3-1-x86_64.pkg.tar.zst from the release page
sha256sum -c --ignore-missing SHA256SUMS.txt        # verify, optional but recommended
sudo pacman -U ./konneva-0.2.3-1-x86_64.pkg.tar.zst
konneva                            # start the widget
```

Uninstall:

```bash
sudo pacman -Rns konneva
```

Dependencies come from the official Arch repositories. Enable “Start with
system” in Konneva Settings for autostart.

Local source build (alternative):

```bash
cd packaging/linux
makepkg -si
```

The package installs `/usr/bin/konneva`, `/usr/share/applications/konneva.desktop`
and the hicolor icons. Runtime dependencies: WebKitGTK 4.1, GTK 3, librsvg.

`konneva` opens the compact widget; the expand button opens the dashboard and
the chevron hides it to the tray. `konneva --autostart` starts minimized to the
tray. If your Hyprland session does not honour XDG autostart, add the snippet
shown in Help (`exec-once = /usr/bin/konneva --autostart`).

### Hyprland / Omarchy widget placement

Wayland does not let an application place its own window, and Hyprland tiles a
frameless window unless it is told to float. On launch Konneva adds a
**session-only** Hyprland rule so the widget opens floating at the bottom-right
of the focused monitor. The rule disappears when Hyprland restarts; it does not
edit your config files. Set `KONNEVA_DISABLE_HYPRLAND_RULE=1` to opt out.

To make the rule permanent (and survive a compositor restart), add this to
`~/.config/hypr/hyprland.lua`:

```lua
hl.window_rule({
  match = { class = "^(konneva)$" },
  float = true,
  size = { "392", "480" },
  move = { "(monitor_w-window_w-16)", "(monitor_h-window_h-16)" },
})
```

On GNOME/KDE the window opens as a normal window; the tray and dashboard still
work, but always-on-top and exact bottom-right placement are compositor
decisions.

## Ubuntu LTS

```bash
sudo apt install ./Konneva_0.2.3_amd64.deb
```

The package is per-machine because `.deb` installation uses system paths.
Start it from the application menu or run `konneva`.

## Fedora

```bash
sudo dnf install ./Konneva-0.2.3-1.x86_64.rpm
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
