# Release process

## Preconditions

- CI green on `main`.
- Phase 8 hardening checklist complete enough for the release scope.
- A signing decision is recorded in `docs/decisions.md`.
- `docs/support-matrix.md` lists only tested platforms.
- No credentials, captures or private planning files in the repo.

## Build artifacts

The `Release artifacts` workflow (`.github/workflows/release.yml`) can be run
manually or on a `v*` tag. It builds:

- Ubuntu `.deb`
- Fedora `.rpm`
- Windows NSIS `.exe`
- `SHA256SUMS.txt`

The workflow uploads **workflow artifacts only**. It does not publish a GitHub
Release. Publishing is a manual decision after signing and clean-machine testing.

## Signing

Windows build:

1. Configure repository secrets `WINDOWS_CERTIFICATE_BASE64` and
   `WINDOWS_CERTIFICATE_PASSWORD` (PFX base64 + password), or use a hardware
   token outside CI.
2. The workflow runs `tauri build --no-bundle`, signs
   `target/release/konneva.exe`, bundles NSIS, then signs the installer.
3. Verify both with `signtool verify /pa`.
4. Record the signing identity and SmartScreen result in the release notes.

If no certificate is configured, the workflow emits a warning and produces an
**unsigned pilot**. Do not publish it as the final release.

Linux packages are not GPG-signed yet; publish SHA-256 checksums and say so.

## Publish

1. Create the tag `v<version>`.
2. Run the release workflow and download all artifacts.
3. Test on a clean Windows 11 machine and each claimed Linux environment.
4. Fill `docs/release-notes-template.md`; include known issues, portal versions
   tested, signing status and hashes.
5. Create the GitHub Release with artifacts, `SHA256SUMS.txt`, install/uninstall
   links and support matrix.
6. Push the AUR `PKGBUILD`/`.SRCINFO` with the tarball SHA-256 filled in.
7. Keep the previous release available for rollback.
8. Ask a second person to install from the docs alone (Phase 8 gate).

## Rollback

No auto-update. Users reinstall the previous artifact after verifying its
checksum. Keep old releases and checksums published.

## Versioning

- Semantic version for the app.
- Update `CHANGELOG.md`.
- Keep the Tauri `version`, workspace version and package versions consistent.
