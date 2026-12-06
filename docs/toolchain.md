# Toolchain and platform prerequisites

Verified on **2026-12-06** on Omarchy 4.5.0 (Hyprland 0.56.2, kernel
`7.2.15-1-omarchy`). The Windows column records what the scaffold requires; the
GitHub Actions `windows-latest` job is the build evidence until a physical
Windows 11 machine is available.

## Verified versions

| Component | Version | Source / note |
|---|---|---|
| Rust | 1.96.1 | `rustup`, pinned in `src-tauri/rust-toolchain.toml`; workspace MSRV is 1.92 |
| Cargo | 1.96.1 | same toolchain |
| Node.js | 26.2.0 | LTS line, `node --version` |
| npm | 11.13.0 | `npm --version` |
| Tauri CLI | 2.13.0 | local dev dependency `ui/node_modules/@tauri-apps/cli` |
| Tauri crate | 2.13.0 | `tauri`, features `tray-icon`, `image-png` (plus Linux-only `linux-ksni`) |
| tauri-build | 2.8.0 | build script |
| React | 19.3.1 | UI |
| Vite | 8.4.1 | UI build |
| TypeScript | 5.9.3 | UI type-check |
| WebKitGTK | 2.54.1 | `webkit2gtk-4.1` |
| GTK | 3.24.52 | `gtk+-3.0` |
| librsvg | 2.63.3 | `librsvg-2.0` |
| NetworkManager / nmcli | 1.58.1-2 | Linux Wi-Fi backend |
| Omarchy | 4.5.0 | `omarchy-version` |
| Hyprland | 0.56.2 | `hyprctl version` |

## Commands

```bash
# Rust workspace (run from src-tauri/)
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit

# UI
npm --prefix ui ci
npm --prefix ui run build

# Desktop shell (starts Vite on :1420 and the Tauri window)
cd src-tauri && ../ui/node_modules/.bin/tauri dev
```

The Tauri CLI runs `beforeDevCommand`/`beforeBuildCommand` from the repository
root, which is why `tauri.conf.json` uses `npm --prefix ui ...` rather than a
path relative to `src-tauri/`.

On a fresh clone, build the dashboard once **before** running the Rust commands:
`tauri::generate_context!` embeds `ui/dist`, so `cargo check`/`cargo test` fail
with a missing-`frontendDist` error until `npm --prefix ui run build` has run.
CI does this automatically.

## Linux prerequisites

Arch / Omarchy:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 librsvg
```

Ubuntu LTS:

```bash
sudo apt install build-essential curl wget file libssl-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev
```

Fedora:

```bash
sudo dnf install gcc gcc-c++ make curl wget file openssl-devel \
  webkit2gtk4.1-devel gtk3-devel librsvg2-devel libappindicator-gtk3-devel
```

`libappindicator` remains a **build** dependency of the current tray stack, but
`ldd target/debug/konneva` on this Omarchy machine does **not** load
`libappindicator` at runtime when `linux-ksni` is enabled. Recheck this after
the tray lands in Phase 4 and declare only the dependencies the final binary
actually needs.

## Windows prerequisites

- Visual Studio 2022 Build Tools with the **Desktop development with C++**
  workload (MSVC + Windows SDK).
- Microsoft Edge WebView2 Runtime (present on current Windows 11; the installer
  must handle the bootstrapper case).
- Rust stable 1.96.1 (or the pinned toolchain) and Node 26 LTS.
- No administrator rights are required to build or run per-user.

The `rust-windows` CI job builds the workspace on `windows-latest` to catch
MSVC/WebView2 regressions. It does not replace the Phase 7 clean-machine test.

## Version policy

- Pin the Rust toolchain; do not rely on "whatever stable is".
- Keep the Tauri crate and CLI on the same minor line.
- Record version changes here when they are deliberate, not on every lockfile
  bump.
