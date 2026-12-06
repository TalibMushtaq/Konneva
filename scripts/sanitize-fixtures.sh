#!/usr/bin/env bash
# Sanitize a raw portal capture into a reviewable fixture.
#
# Usage:
#   scripts/sanitize-fixtures.sh <raw-file> <output-file> [--force]
#
# This is a helper, not a guarantee. Always review the output manually before
# committing it. Raw captures must never be committed.
set -euo pipefail

if [[ $# -lt 2 ]]; then
  echo "usage: $0 <raw-file> <output-file> [--force]" >&2
  exit 2
fi

INPUT="$1"
OUTPUT="$2"
FORCE="${3:-}"

if [[ ! -f "$INPUT" ]]; then
  echo "error: input not found: $INPUT" >&2
  exit 2
fi

if [[ -e "$OUTPUT" && "$FORCE" != "--force" ]]; then
  echo "error: output exists: $OUTPUT (use --force to overwrite)" >&2
  exit 2
fi

mkdir -p "$(dirname "$OUTPUT")"

python3 - "$INPUT" "$OUTPUT" <<'PY'
from __future__ import annotations

import re
import sys
from pathlib import Path

source = Path(sys.argv[1])
target = Path(sys.argv[2])

text = source.read_text(encoding="utf-8", errors="replace")

# Order matters: headers and explicit fields first, then identifiers, then addresses.
patterns: list[tuple[str, re.Pattern[str], str]] = [
    (
        "password fields",
        re.compile(r"(?i)\b(httpd_password|j_password|password|passwd|pwd|pass)=([^&\s\"'<>]+)"),
        r"\1=REDACTED_PASSWORD",
    ),
    (
        "username fields",
        re.compile(r"(?i)\b(httpd_username|j_username|username|user|login|studentid|student_id)=([^&\s\"'<>]+)"),
        r"\1=REDACTED_USERNAME",
    ),
    (
        "session/token fields",
        re.compile(r"(?i)\b(session(?:id|_id)?|token|csrf|auth|authorization)=([^&\s\"'<>]+)"),
        r"\1=REDACTED_TOKEN",
    ),
    (
        "cookie/authorization headers",
        re.compile(r"(?im)^(Set-Cookie|Cookie|Authorization)\s*:\s*.*$"),
        r"\1: REDACTED",
    ),
    (
        "timestamps",
        re.compile(r"(?i)\b(a)=(\d{10,13})\b"),
        r"\1=REDACTED_TIMESTAMP",
    ),
    (
        "email addresses",
        re.compile(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b"),
        "student@example.edu",
    ),
    (
        "MAC addresses",
        re.compile(r"\b(?:[0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}\b"),
        "REDACTED_MAC",
    ),
    (
        "IPv6 addresses",
        re.compile(r"\b(?:[0-9A-Fa-f]{1,4}:){2,7}[0-9A-Fa-f]{1,4}\b"),
        "2001:db8::1",
    ),
    (
        "IPv4 addresses",
        re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b"),
        "192.0.2.1",
    ),
    (
        "long hex tokens",
        re.compile(r"\b[0-9a-fA-F]{16,}\b"),
        "REDACTED_TOKEN",
    ),
]

counts: list[tuple[str, int]] = []
for label, pattern, replacement in patterns:
    text, count = pattern.subn(replacement, text)
    counts.append((label, count))

target.write_text(text, encoding="utf-8")

print(f"sanitized: {source} -> {target}")
for label, count in counts:
    if count:
        print(f"  {label}: {count}")
print()
print("MANUAL REVIEW REQUIRED:")
print("  - usernames, passwords, emails, student IDs")
print("  - cookies, session IDs, CSRF tokens, Authorization headers")
print("  - MAC addresses, device names, public/private IPs")
print("  - screenshots and HAR files (never commit raw)")
print("  - run scripts/check-no-secrets.sh before committing")
PY
