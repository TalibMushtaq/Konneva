#!/usr/bin/env bash
# Heuristic secret scan for the repository.
#
# This is not a guarantee. It catches common token formats, private keys and
# forbidden raw-capture artifacts. Review any hit manually.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail=0

report() {
  echo "[secret-scan] $*" >&2
  fail=1
}

echo "[secret-scan] scanning tracked working tree"

# Common credential/token patterns.
if grep -RInE \
  --exclude-dir=.git \
  --exclude-dir=node_modules \
  --exclude-dir=target \
  --exclude='*.png' \
  --exclude='*.jpg' \
  --exclude='*.jpeg' \
  --exclude='*.gif' \
  --exclude='*.ico' \
  --exclude='*.pdf' \
  -e '-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----' \
  -e 'gh[pousr]_[A-Za-z0-9]{20,}' \
  -e 'github_pat_[A-Za-z0-9_]{20,}' \
  -e 'AKIA[0-9A-Z]{16}' \
  -e 'AIza[0-9A-Za-z_-]{35}' \
  -e 'xox[baprs]-[A-Za-z0-9-]{10,}' \
  . ; then
  report "found a string matching a known credential/token pattern"
fi

# Raw captures and HAR files must not be committed.
while IFS= read -r -d '' file; do
  report "raw capture artifact present: ${file#./}"
done < <(find . \
  -path ./.git -prune -o \
  -path '*/target' -prune -o \
  -path '*/node_modules' -prune -o \
  -type f \( -name '*.har' -o -name '*-raw.*' \) -print0)

if [[ -d docs/fixtures ]]; then
  while IFS= read -r -d '' dir; do
    if find "$dir" -type f -print -quit | grep -q .; then
      report "raw fixture directory is not empty: ${dir#./}"
    fi
  done < <(find docs/fixtures -type d -name raw -print0)
fi

# Private key material outside the ignored paths.
while IFS= read -r -d '' file; do
  report "private key material present: ${file#./}"
done < <(find . \
  -path ./.git -prune -o \
  -path '*/target' -prune -o \
  -path '*/node_modules' -prune -o \
  -type f \( -name '*.pem' -o -name '*.key' -o -name '*.p12' -o -name '*.pfx' -o -name '*.jks' \) -print0)

if [[ "$fail" -ne 0 ]]; then
  echo "[secret-scan] FAILED — review the findings above." >&2
  exit 1
fi

echo "[secret-scan] OK — no obvious secrets found."
echo "[secret-scan] This is a heuristic; manual review is still required."
