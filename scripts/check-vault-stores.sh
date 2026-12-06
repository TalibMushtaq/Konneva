#!/usr/bin/env bash
# Fail if the vault links a mock/plaintext store or loses an explicit store.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/src-tauri"

linux_tree="$(cargo tree -p konneva-vault --edges normal --prefix none)"
windows_tree="$(cargo tree -p konneva-vault --target x86_64-pc-windows-msvc --edges normal --prefix none)"

fail=0

require() {
  local tree="$1"
  local pattern="$2"
  local label="$3"
  if ! grep -Eq "$pattern" <<<"$tree"; then
    echo "[vault-stores] missing $label" >&2
    fail=1
  fi
}

forbid() {
  local tree="$1"
  local pattern="$2"
  local label="$3"
  if grep -Eq "$pattern" <<<"$tree"; then
    echo "[vault-stores] forbidden $label is linked" >&2
    fail=1
  fi
}

require "$linux_tree" '^keyring-core ' 'keyring-core'
require "$linux_tree" '^zbus-secret-service-keyring-store ' 'Secret Service store'
require "$windows_tree" '^windows-native-keyring-store ' 'Windows Credential Manager store'

# The keyring-core sample/mock store and plaintext backends must never ship.
forbid "$linux_tree" '^keyring ' 'generic keyring crate'
forbid "$linux_tree" '^linux-keyring ' 'legacy linux-keyring'
forbid "$linux_tree" '^mock-keyring ' 'mock keyring'
forbid "$windows_tree" '^keyring ' 'generic keyring crate'
forbid "$windows_tree" '^mock-keyring ' 'mock keyring'

if [[ "$fail" -ne 0 ]]; then
  echo "[vault-stores] FAILED" >&2
  exit 1
fi

echo "[vault-stores] OK — explicit Secret Service and Windows stores only."
