# Autostart

Konneva uses a small custom module instead of a plugin so it controls the
command line and the “start minimized” behaviour.

## Windows

- Writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Konneva` to
  `"<install path>\konneva.exe" --autostart`.
- No administrator rights.
- The value is read back after writing; a mismatch is reported.
- Disabling removes the value; uninstall should call the same path.

## Linux

- Writes `~/.config/autostart/konneva.desktop`:
  ```ini
  [Desktop Entry]
  Type=Application
  Name=Konneva
  Exec="/path/to/konneva" --autostart
  Terminal=false
  X-GNOME-Autostart-enabled=true
  ```
- Read-back is verified; disabling removes the file.

## Hyprland / Omarchy

XDG autostart is not always honoured by a bare Hyprland session. Add this to the
compositor config if needed:

```text
exec-once = /path/to/konneva --autostart
```

The dashboard's Help screen exposes the same snippet through
`get_hyprland_snippet`.

## Behaviour

- `--autostart` starts hidden to the tray.
- If no tray watcher is available, the window is shown so the app is never
  silently headless.
- Closing the dashboard hides it; the supervisor keeps running.
- Tray → Quit (or the IPC `quit` command) cancels monitors, timers and
  in-flight probe/login work before exiting.

## Evidence

| Date | Check | Result |
|---|---|---|
| 2026-12-07 | Linux `.desktop` enable → read-back → disable | PASS (temp config home) |
| 2026-12-07 | `--autostart` starts hidden on Omarchy | PASS |
| Pending | Windows HKCU Run on real hardware | Hardware gate |
| Pending | GNOME without AppIndicator / KDE tray | Hardware/platform gate |
