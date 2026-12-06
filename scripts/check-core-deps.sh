#!/usr/bin/env bash
# Guard the pure crates against accidental OS/UI/network dependencies.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/src-tauri"

FORBIDDEN='^(tauri|keyring|keyring-core|windows|windows-sys|zbus|reqwest|tokio) '
CRATES=(
  konneva-types
  konneva-provider-api
  konneva-provider-sophos
  konneva-state
  konneva-redact
)

fail=0

for crate in "${CRATES[@]}"; do
  tree="$(cargo tree -p "$crate" --edges normal --prefix none)"
  if grep -Eq "$FORBIDDEN" <<<"$tree"; then
    echo "[core-deps] forbidden dependency in $crate:" >&2
    grep -E "$FORBIDDEN" <<<"$tree" >&2
    fail=1
  fi
done

if [[ "$fail" -ne 0 ]]; then
  echo "[core-deps] FAILED" >&2
  exit 1
fi

echo "[core-deps] OK — pure crates have no OS/UI/network dependencies."
