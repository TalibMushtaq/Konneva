# Linux packaging

**Status: Phase 7 prep.** AUR `PKGBUILD`/`.SRCINFO` and Tauri deb/rpm
configuration exist. The `.deb`/`.rpm` were not built locally (this Omarchy host
has no `dpkg-deb`/`rpmbuild`); the release workflow builds them on Ubuntu/Fedora.
Package installation on Ubuntu/Fedora and GNOME/KDE still needs hardware tests.

## Target

- Arch/Omarchy: AUR `PKGBUILD` and a native package.
- Ubuntu LTS: `.deb` built in the release workflow.
- Fedora: `.rpm` built in the release workflow.
- `.desktop` entry and icons.
- Runtime dependencies: `webkit2gtk-4.1`, GTK 3, `librsvg`; `libappindicator` is
  a build dependency of the tray stack but was not loaded at runtime with
  `linux-ksni` on Omarchy.

## Checklist

- [x] Create `PKGBUILD` and `.SRCINFO`.
- [x] Declare runtime/make dependencies.
- [x] Install the app launcher (`konneva.desktop`) and icons in the package.
- [x] Install/remove the autostart entry via the app setting (not packaged as a
  static file; `~/.config/autostart/konneva.desktop` is written by the app).
- [x] Verify `konneva` opens the dashboard and `konneva --autostart` starts
  minimized (dev binary).
- [ ] Build/install on Omarchy 4, Ubuntu LTS/GNOME and Fedora/GNOME.
- [ ] Verify tray, keyring, autostart, login on each.
- [ ] Verify uninstall removes the autostart entry.
- [ ] Publish the AUR package and GitHub Releases artifacts.
- [x] Publish SHA-256 workflow/script.
- [ ] List only tested distro/desktop combinations in the support matrix.

## Packaging notes

- `PKGBUILD` currently has `sha256sums=('SKIP')`; replace it with the published
  release tarball SHA-256 before AUR submission. Regenerate `.SRCINFO`.
- The Tauri deb/rpm dependency names are pinned in `tauri.conf.json`.
- Do not assume Waybar. Omarchy 4 uses Quickshell/omarchy-shell.
- GNOME needs AppIndicator support for SNI tray icons.
- XDG autostart may not be honoured by every Hyprland setup; document `exec-once`.
- Do not ship an untested AppImage as “supported.”
