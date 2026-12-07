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
- **Review date: 2027-03-31.** OV signing is deferred because there is no
  budget, so replacement depends on future funding; the pilot remains limited
  and clearly labelled until then.
- **No auto-update.** Testers reinstall manually after verifying the new hash.
- **No claim of full support.** The support matrix still lists only tested
  platforms/providers.

## Distribution channel

- **Channel:** GitHub **pre-release** `v0.2.3`, shared by direct link; no public
  announcement.
- **Initial testers:** project owner and classmates who receive the link
  directly. Do not repost the installer to group chats or the wider student
  body.
- **Artifacts:** NSIS `.exe` (unsigned), `.deb`, `.rpm`, `SHA256SUMS.txt`,
  `UNSIGNED-PILOT.txt`.
- **Website:** <https://konneva.dartalib.tech>
- **Release URL:** <https://github.com/TalibMushtaq/Konneva/releases/tag/v0.2.3>
- **Status:** `v0.2.3` published 2026-12-07 as a pre-release (`v0.2.2` remains available for rollback). Windows install/SmartScreen
  and Linux GUI/tray/login still need tester reports.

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

OV signing is **deferred because there is no budget**. At the 2027-03-31 review,
choose a funded path (OV, a free open-source signing programme, or another
option). If none is available, keep the pilot limited and labelled rather than
presenting it as the final release.

1. Confirm funding and the signing path.
2. Sign the executable and installer; timestamp.
3. Verify both with `signtool verify /pa`.
4. Test SmartScreen on clean Windows 11.
5. Publish the signed replacement and mark the pilot as withdrawn.
