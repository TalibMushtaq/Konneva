# Unsigned pilot

**Decision:** the first Windows distribution is an **unsigned pilot**, not the
final v1 release. OV code signing remains the replacement path.

## Why

The OV certificate is not purchased yet. Shipping unsigned as a normal public
release would hide a real SmartScreen/antivirus risk from students. A clearly
labelled pilot lets a small group test the app while the certificate is procured.

## Pilot terms

- **Limited distribution.** Share only with named testers; do not present it as
  the general student download.
- **Label everywhere.** Release title, release notes and the artifact include
  “UNSIGNED PILOT”. Do not call it “stable” or “final”.
- **Checksums required.** Publish `SHA256SUMS.txt`; testers verify it before
  running the installer.
- **SmartScreen warning is expected.** Document what appears; do not tell users
  to disable SmartScreen.
- **Replacement date: 2027-03-31**, or sooner if the OV certificate is issued.
  At that point the pilot is withdrawn and replaced by a signed build.
- **No auto-update.** Testers reinstall manually after verifying the new hash.
- **No claim of full support.** The support matrix still lists only tested
  platforms/providers.

## Distribution channel

The release workflow builds artifacts but does not publish a GitHub Release.
For the pilot, create a **GitHub pre-release** with:

- the NSIS `.exe` (and Linux packages if tested),
- `SHA256SUMS.txt`,
- “UNSIGNED PILOT” in the title and body,
- install/uninstall links,
- known issues and the replacement date.

Keep the feature set frozen during the pilot; only security/crash fixes.

## Tester checklist

- [ ] Verify SHA-256 before installing.
- [ ] Expect Windows SmartScreen warning; record the exact wording.
- [ ] Install without admin; confirm per-user location.
- [ ] Launch, configure a profile, save credentials, log in.
- [ ] Reconnect Wi-Fi and restart the app.
- [ ] Confirm uninstall removes the app and the autostart entry.
- [ ] Report the Windows edition/build, WebView2 version and any antivirus
      warning.

## Replacement plan

1. Confirm OV applicant/CA/budget.
2. Sign the executable and installer; timestamp.
3. Verify both with `signtool verify /pa`.
4. Test SmartScreen on clean Windows 11.
5. Publish the signed replacement and mark the pilot as withdrawn.
