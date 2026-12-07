# Konneva 0.2.2 — 2026-12-07

## Status: UNSIGNED PILOT

Test build. Verify the SHA-256 before running; expect SmartScreen because the
build is unsigned.

## Fix in this build

- Fixed the Windows Wi-Fi snapshot that could report **“No Wi-Fi connection
  detected”** while the PC was connected.
- The Windows query now:
  - finds Wi-Fi adapters by `ifType`, physical media type and description
  - prefers the adapter that has a Windows connection profile
  - falls back to `netsh wlan show interfaces` for the SSID
  - handles UTF-16 PowerShell output
  - logs the PowerShell error if the query fails
- The setup “Current connection” banner now uses the fresh Wi-Fi scan result,
  so a stale status snapshot no longer produces a false “no Wi-Fi” message.

## Download

| Artifact | SHA-256 |
|---|---|
| `Konneva_0.2.2_x64-setup.exe` | `c73a2ef390dd0fdeeb2314c5a01edde2c725588d251f7c557df6538fd81139ab` |
| `Konneva_0.2.2_amd64.deb` | `ee1118359e988cfa5520ba8e2b7c988d0783a2bfcdc48284f438c9627df0003f` |
| `Konneva-0.2.2-1.x86_64.rpm` | `e630ad02aacfa33e8c4b6f46b5feeb388f2bc46369159df37827e9ff49c8e5e9` |
| `UNSIGNED-PILOT.txt` | `104e33476de3abdb3964bb95f12f824ac196e7f6e1ca9ea7fa292fe4e011e268` |

Windows PowerShell:

```powershell
Get-FileHash .\Konneva_0.2.2_x64-setup.exe -Algorithm SHA256
```

## Test

1. Install over `0.2.1` or quit the old app first, then launch `0.2.2`.
2. Connect to the campus Wi-Fi.
3. Open setup → Network.
4. The banner should show the connected SSID and the scan should mark it
   **Connected**.
5. Click **Check connection**, then continue.
6. If it still fails, open the app log and send the new
   `Windows network query failed` line.

## Known limitations

- The PowerShell/`netsh` Windows path is new and still needs this hardware run.
- Wi-Fi state polls every 15 seconds; a just-joined network can take a moment.
- Ubuntu/Fedora GUI/login and the signed Windows build remain pending.
