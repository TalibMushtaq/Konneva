# Windows packaging

**Status: Phase 7 prep.** NSIS per-user configuration and a signing-ready CI
workflow exist. No physical Windows install/SmartScreen test has run, and no
certificate is configured yet.

## Target

- Per-user NSIS installer (no admin) — configured via
  `bundle.windows.nsis.installMode = "currentUser"`.
- “Start with Windows” is an in-app opt-in (Settings/wizard) that writes HKCU Run;
  the installer does not silently add it. A custom installer checkbox is still
  deferred.
- WebView2 download bootstrapper — configured in `tauri.conf.json`.
- Signed installer **and** executable before public distribution.

## Checklist

- [x] Configure Tauri NSIS bundle.
- [x] Per-user install mode.
- [ ] Optional installer checkbox for autostart (currently in-app only).
- [x] WebView2 prerequisite handling documented in `docs/install.md`.
- [ ] Sign executable + installer; timestamp (workflow hook ready, no cert).
- [ ] Verify with `signtool verify /pa` on a real artifact.
- [ ] Test SmartScreen on a clean Windows 11 machine.
- [ ] Install/uninstall without admin.
- [ ] Uninstall removes the HKCU Run entry.
- [ ] Publish SHA-256 and install/uninstall docs.

## Signing

Because other students will install Konneva, unsigned builds are not acceptable
for a public release. **The signing path is still open until a certificate or
Azure eligibility is confirmed.**

| Option | Status |
|---|---|
| Azure Artifact Signing | Eligibility not checked; individual eligibility is limited |
| OV certificate | Not purchased |
| EV certificate | Not planned for v1 |
| Unsigned pilot | Prepared by CI, clearly labelled, not published as final |

The release workflow signs the executable **before** NSIS bundling and signs the
installer afterwards when `WINDOWS_CERTIFICATE_BASE64` and
`WINDOWS_CERTIFICATE_PASSWORD` secrets exist. Never commit certificates or keys.

## References

- `docs/install.md`
- `docs/uninstall.md`
- `docs/release-process.md`
- `docs/decisions.md`
