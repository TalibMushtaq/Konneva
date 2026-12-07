# OV code-signing certificate plan

**Decision:** Konneva uses an **OV (Organization Validation) code-signing
certificate** for Windows releases. This was chosen over Azure Artifact Signing,
EV and an unsigned pilot.

> Certificate procurement has not started. OV issuance requires the applicant to
> pass organization/identity validation; confirm that the applicant (or a
> registered organization acting for the project) qualifies before paying.

## What OV requires

- Legal applicant identity: registered organization details, address, phone and
  usually a D-U-N-S number or equivalent business verification. Some CAs offer
  individual/identity-validated code-signing products; confirm with the CA.
- Private-key protection: current CA/Browser Forum rules require the key on a
  FIPS 140-2 Level 2 (or higher) hardware token/HSM. Many CAs no longer issue an
  exportable PFX.
- Timestamping: use an RFC 3161 timestamp service so signatures remain valid
  after the certificate expires.
- Sign the **application executable and the installer**. Signing only the
  installer is not enough.

## Procurement checklist

- [ ] Confirm the legal applicant and organization documents.
- [ ] Get quotes/lead times from at least two CAs (DigiCert, Sectigo, SSL.com,
      GlobalSign or an equivalent).
- [ ] Choose hardware token vs. cloud HSM/remote signing. Compare CI support.
- [ ] Record budget, approval and expected issue date in `docs/decisions.md`.
- [ ] Keep the token/HSM, PIN/password and PFX out of git and CI logs.
- [ ] Store the certificate subject/serial/thumbprint and validity dates in the
      release notes; never publish the private key.

## Option A — hardware token on a Windows signing machine

1. Complete CA identity validation and receive the token.
2. Install the CA middleware and certificate on the signing machine.
3. Build the unsigned executable and NSIS installer:
   ```powershell
   cd src-tauri
   ..\ui\node_modules\.bin\tauri.cmd build --no-bundle
   ..\ui\node_modules\.bin\tauri.cmd bundle --bundles nsis
   ```
4. Sign both with the certificate thumbprint:
   ```powershell
   signtool sign /sha1 <THUMBPRINT> /fd SHA256 `
     /tr http://timestamp.digicert.com /td SHA256 `
     target\release\konneva.exe
   signtool sign /sha1 <THUMBPRINT> /fd SHA256 `
     /tr http://timestamp.digicert.com /td SHA256 `
     target\release\bundle\nsis\Konneva_<version>_x64-setup.exe
   ```
5. Verify both:
   ```powershell
   signtool verify /pa target\release\konneva.exe
   signtool verify /pa target\release\bundle\nsis\Konneva_<version>_x64-setup.exe
   ```
6. Rebuild the installer **after** signing the executable if the bundler patched
   it; verify the installed `konneva.exe` is still signed.
7. Run the SmartScreen test on a clean Windows 11 machine and record what users
   see.

## Option B — CA cloud signing / CI

If the CA offers a CI-friendly cloud HSM (for example DigiCert KeyLocker or
SSL.com eSigner):

- Store API credentials in GitHub Actions secrets.
- Sign the executable before NSIS bundling and the installer afterwards.
- Timestamp with RFC 3161.
- Verify with `signtool verify /pa` in the workflow.
- Do not put the private key or one-time signing PIN in the repository.

The current `.github/workflows/release.yml` has a PFX-based hook
(`packaging/windows/sign.ps1`) for CAs that provide an exportable PFX. Most OV
tokens do **not**; in that case use Option A or replace the hook with the CA's
cloud-signing command. Do not ship an unsigned installer while claiming OV.

## Release-note fields

Record:

- Signing identity (organization/common name)
- Certificate serial and thumbprint (short form)
- Validity period
- Timestamp authority
- `signtool verify /pa` result
- SmartScreen result on a clean Windows 11 machine
- Whether the application executable and installer are both signed

## Current status

- [x] Decision: OV certificate as the replacement path
- [x] First distribution: **unsigned pilot** (see `docs/unsigned-pilot.md`)
- [ ] Applicant/organization qualification confirmed
- [ ] CA and budget chosen
- [ ] Certificate issued
- [ ] Executable + installer signed and timestamped
- [ ] `signtool verify /pa` passed for both
- [ ] SmartScreen result recorded
- [ ] Workflow switched from unsigned-pilot warning to signed release
- [ ] Unsigned pilot withdrawn by 2027-03-31 (or sooner)
