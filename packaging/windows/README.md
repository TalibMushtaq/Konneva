# Windows packaging

**Status: Phase 7.** Nothing here is built or tested yet.

## Target

- Per-user NSIS installer (no admin).
- Optional “Start with Windows” checkbox (writes HKCU Run).
- WebView2 bootstrapper if the runtime is missing.
- Signed installer **and** executable before public distribution.

## Checklist

- [ ] Configure Tauri NSIS bundle.
- [ ] Per-user install mode.
- [ ] Optional autostart checkbox.
- [ ] WebView2 prerequisite handling documented.
- [ ] Sign executable + installer; timestamp.
- [ ] Verify with `signtool verify /pa`.
- [ ] Test SmartScreen on a clean Windows 11 machine.
- [ ] Install/uninstall without admin.
- [ ] Uninstall removes the HKCU Run entry.
- [ ] Publish SHA-256 and install/uninstall docs.

## Signing

Because other students will install Konneva, unsigned builds are not acceptable for a public release. **The signing path is deliberately deferred until before Phase 7.** When it is decided, choose one:

1. Azure Artifact Signing (formerly Trusted Signing) if eligible.
2. OV code-signing certificate.
3. EV certificate only if needed.
4. A clearly labelled unsigned pilot, limited distribution, with a plan to replace it.

Do not commit certificates, private keys or PFX/P12 files. Use CI secrets or a hardware token.

## References

- `docs/decisions.md`
- Internal implementation plan (not published)
