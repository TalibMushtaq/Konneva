# Release notes template

Use this template for every tagged release. Delete sections that do not apply;
never claim an untested platform or an unsigned build as signed.

```markdown
# Konneva <version> — <date>

## Status
- [ ] Signed Windows build (or: **UNSIGNED PILOT**, limited distribution)
- [ ] Linux packages built and tested
- [ ] Checksums published

## Download
| Artifact | SHA-256 |
|---|---|
| Konneva-<version>-setup.exe | |
| konneva_<version>_amd64.deb | |
| konneva-<version>-1.x86_64.rpm | |
| Arch AUR: konneva <version> | |

Verify:
```bash
sha256sum -c SHA256SUMS.txt
# Windows PowerShell:
Get-FileHash .\Konneva-<version>-setup.exe -Algorithm SHA256
```

## Supported matrix
See `docs/support-matrix.md`. Only list combinations actually tested this cycle.

## Portal versions tested
- Sophos/Cyberoam portal on the college Wi-Fi; gateway/port 8090 (SSID redacted)

## Known issues
- Maximum-login-limit and natural session-expiry shapes still pending.
- Windows WLAN/IP Helper and physical GNOME/KDE packages need hardware runs.
- Unsigned pilot: SmartScreen/Elevated prompts may appear; verify the checksum.

## Install / uninstall
See `docs/install.md` and `docs/uninstall.md`.

## Signing
- Status: **UNSIGNED PILOT** (first distribution). Signing is deferred because
  there is no budget.
- Limited distribution, SHA-256 verified, SmartScreen warning documented,
  review by **2027-03-31**. Do not call this the final public release.
- If signing is funded later: record certificate subject, serial/thumbprint,
  validity, timestamp authority and `signtool verify /pa` result for both
  executable and installer.

## Rollback
Keep the previous version's artifacts and checksums available. v1 has no
auto-update; reinstall the previous artifact manually.
```
