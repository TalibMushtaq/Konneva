#!/usr/bin/env bash
# Generate SHA-256 checksums for release artifacts in a directory.
# Usage: scripts/checksums.sh [artifact-dir] [output-file]
set -euo pipefail

dir="${1:-dist}"
out="${2:-$dir/SHA256SUMS.txt}"

[[ -d "$dir" ]] || { echo "artifact directory not found: $dir" >&2; exit 2; }

find "$dir" -maxdepth 1 -type f ! -name "$(basename "$out")" -print0 |
  sort -z |
  xargs -0 sha256sum >"$out"

echo "wrote $out"
cat "$out"
