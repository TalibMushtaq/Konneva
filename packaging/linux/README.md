# Linux packaging

**Status: Phase 7.** Nothing here is built or tested yet.

## Target

- Arch/Omarchy: AUR `PKGBUILD` and a native package.
- Confirmed student distros: add `.deb`/`.rpm` only if needed and tested.
- `.desktop` entry and icons.
- Runtime dependencies: `webkit2gtk-4.1`, GTK 3, `librsvg`; verify whether `libappindicator` is needed when `linux-ksni` is enabled.

## Checklist

- [ ] Create `PKGBUILD`.
- [ ] Declare runtime/make dependencies accurately.
- [ ] Install the app launcher (`konneva.desktop`) and icons.
- [ ] Install/remove the autostart entry (`konneva-autostart.desktop`) via the app’s autostart setting.
- [ ] Verify `konneva` opens the dashboard and `konneva --autostart` starts minimized.
- [ ] Test on Omarchy 4 and each confirmed distro/desktop.
- [ ] Verify tray, keyring, autostart, login.
- [ ] Verify uninstall removes the autostart entry.
- [ ] Publish SHA-256 for downloadable packages.
- [ ] List only tested distro/desktop combinations in the support matrix.

## Notes

- Do not assume Waybar. Omarchy 4 uses Quickshell/omarchy-shell.
- GNOME needs AppIndicator support for SNI tray icons.
- XDG autostart may not be honoured by every Hyprland setup; document an `exec-once` snippet.
- Do not ship an untested AppImage as “supported.”
