# Konneva 1.1.0

- Automatic portal login now waits a random 20–30 seconds. **Log in now** skips the wait, and a rejected password, session limit, or blocked account pauses automatic login.
- **Use current Wi-Fi** fills the Wi-Fi name and shows connection details. Editing or canceling a form while the lookup runs preserves that choice.
- Desktop can reactivate a saved campus Wi-Fi profile after a dropout. It checks the current connection again immediately before activation. Android offers **Open Wi-Fi settings**.
- Saved portal credentials are **unencrypted on the device**. The app migrates readable legacy credentials into private local storage. Clearing a desktop credential prevents a later re-import of the legacy copy.

Use the [installation guide](https://konneva.dartalib.tech) and compare downloaded files against `SHA256SUMS.txt`. The Windows distribution remains an unsigned pilot and may trigger SmartScreen. The Android APK is sideloaded. Ubuntu and Fedora packages are provided for testing.

Automated tests cover the reconnect guard and login pause. Physical Wi-Fi activation and credential migration on existing devices still need verification.
