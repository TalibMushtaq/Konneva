# Konneva branding

## Files

| File | Purpose |
|---|---|
| `konneva-icon.svg` | Source-of-truth vector icon, 1024×1024 |
| `konneva-icon.png` | Raster export, 1024×1024 |

## Colours

| Role | Hex |
|---|---|
| Background | `#101827` |
| Foreground / mark | `#EAF5F7` |
| Accent | `#42D6C5` |

## Usage

- Use the icon as-is; do not stretch, rotate or add effects.
- Keep clear space around the rounded square equal to at least 10% of its width.
- Tray icons need separate high-contrast/monochrome variants per state; do not reuse the full-colour app icon for a 16–24 px tray glyph.
- When the Tauri project exists, generate the platform icon set from the PNG:

```bash
cargo tauri icon assets/branding/konneva-icon.png
```

The generated files go under `src-tauri/icons/`. Commit them so builds are reproducible.
