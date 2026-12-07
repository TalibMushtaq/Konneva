# Windows packaging

**Status: the first Windows distribution is an unsigned pilot; OV code signing
remains the replacement path.** The certificate is not purchased. This is a
deliberate, limited pilot: labelled artifacts, SHA-256 checksums, SmartScreen
expectations and a replacement date of 2027-03-31. No public signed release has
been published.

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
for a public release. **Decision: OV code-signing certificate.** Procurement and
the token/cloud-HSM choice are still pending.

| Option | Status |
|---|---|
| Azure Artifact Signing | Not pursued |
| **OV certificate** | **Chosen; not purchased** |
| EV certificate | Not planned for v1 |
| Unsigned pilot | Prepared by CI, clearly labelled, not published as final |

See [`OV-CERTIFICATE.md`](OV-CERTIFICATE.md) for applicant requirements,
hardware-token/cloud-HSM options, signing and verification commands, and the
release-note fields. The release workflow signs the executable **before** NSIS
bundling and the installer afterwards when `WINDOWS_CERTIFICATE_BASE64` and
`WINDOWS_CERTIFICATE_PASSWORD` secrets exist. Most OV tokens are not exportable,
so a hardware-token signing machine or CA cloud signing is the likely path.
Never commit certificates or keys.

## References

- `docs/install.md`
- `docs/uninstall.md`
- `docs/release-process.md`
- `docs/decisions.md`
