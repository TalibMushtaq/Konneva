#!/usr/bin/env python3
"""Turn a browser HAR file into a sanitized Markdown capture report.

The report is designed to help fill docs/protocol-sophos.md without copying
credentials, cookies, tokens or response bodies into the repository.

It prints:
  - method, scheme/host/path, status, content type
  - query parameter names (values redacted)
  - request header names (values not printed)
  - form/JSON field names (values not printed)
  - cookie names set by the response (values not printed)
  - redirect targets with values redacted
  - a potential-portal-request section

It does NOT print request/response bodies, header values, query values,
cookie values, usernames, passwords or tokens.

Usage:
  scripts/har-report.py capture.har
  scripts/har-report.py capture.har --out /tmp/konneva-har-report.md
  scripts/har-report.py capture.har --host 192.168.3.1
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any
from urllib.parse import parse_qs, urlsplit

REDACTED = "REDACTED"


def safe_url(raw: str) -> tuple[str, str]:
    """Return (safe display URL, host) with userinfo/query values removed."""
    try:
        parts = urlsplit(raw)
    except ValueError:
        return "(unparseable URL)", ""
    host = parts.hostname or ""
    port = f":{parts.port}" if parts.port else ""
    path = parts.path or "/"
    query_keys = sorted(parse_qs(parts.query, keep_blank_values=True).keys())
    query = ""
    if query_keys:
        query = "?" + "&".join(f"{key}={REDACTED}" for key in query_keys)
    return f"{parts.scheme}://{host}{port}{path}{query}", host


def header_names(headers: list[dict[str, Any]] | None) -> list[str]:
    if not headers:
        return []
    return sorted({str(h.get("name", "")).lower() for h in headers if h.get("name")})


def find_header(headers: list[dict[str, Any]] | None, name: str) -> str | None:
    if not headers:
        return None
    wanted = name.lower()
    for header in headers:
        if str(header.get("name", "")).lower() == wanted:
            return str(header.get("value", ""))
    return None


def cookie_names(set_cookie_values: list[str]) -> list[str]:
    names: set[str] = set()
    for value in set_cookie_values:
        first = value.split(";", 1)[0]
        if "=" in first:
            names.add(first.split("=", 1)[0].strip())
    return sorted(names)


def form_field_names(post_data: dict[str, Any] | None) -> tuple[list[str], str]:
    if not post_data:
        return [], ""
    mime = str(post_data.get("mimeType", ""))
    names: set[str] = set()

    for param in post_data.get("params", []) or []:
        name = param.get("name")
        if name:
            names.add(str(name))

    text = post_data.get("text", "")
    if isinstance(text, str) and text:
        if "application/x-www-form-urlencoded" in mime:
            names.update(parse_qs(text, keep_blank_values=True).keys())
        elif "application/json" in mime:
            try:
                payload = json.loads(text)
                if isinstance(payload, dict):
                    names.update(str(key) for key in payload.keys())
            except json.JSONDecodeError:
                pass
        elif "xml" in mime:
            match = re.search(r"<\s*([A-Za-z_][\w:.-]*)", text)
            if match:
                names.add(f"<{match.group(1)}>")

    return sorted(names), mime


def is_potential_portal(entry: dict[str, Any], display_url: str) -> bool:
    request = entry.get("request", {})
    response = entry.get("response", {})
    haystack = " ".join(
        [
            display_url,
            str(request.get("method", "")),
            str(response.get("mimeType", "")),
            " ".join(header_names(request.get("headers"))),
            " ".join(header_names(response.get("headers"))),
        ]
    ).lower()
    markers = ("login", "portal", "sophos", "cyberoam", "captive", "auth", "xml")
    return any(marker in haystack for marker in markers)


def build_report(har: dict[str, Any], host_filter: str | None) -> str:
    log = har.get("log", {})
    entries = log.get("entries", [])
    if not isinstance(entries, list):
        raise ValueError("HAR log.entries is not a list")

    rows: list[str] = []
    portal_rows: list[str] = []
    hosts: set[str] = set()
    cookie_name_set: set[str] = set()
    field_name_set: set[str] = set()

    for index, entry in enumerate(entries, start=1):
        request = entry.get("request", {})
        response = entry.get("response", {})
        raw_url = str(request.get("url", ""))
        display_url, host = safe_url(raw_url)
        if not host:
            continue
        if host_filter and host_filter.lower() not in host.lower():
            continue
        hosts.add(host)

        method = str(request.get("method", ""))
        status = response.get("status", "")
        mime = str(response.get("mimeType", ""))
        fields, post_mime = form_field_names(request.get("postData"))
        field_name_set.update(fields)

        set_cookie_values = [
            str(h.get("value", ""))
            for h in (response.get("headers") or [])
            if str(h.get("name", "")).lower() == "set-cookie"
        ]
        cookies = cookie_names(set_cookie_values)
        cookie_name_set.update(cookies)

        location = find_header(response.get("headers"), "location")
        redirect = ""
        if location:
            redirect_url, _ = safe_url(location)
            redirect = f"→ `{redirect_url}`"

        field_text = ", ".join(f"`{name}`" for name in fields) if fields else "—"
        cookie_text = ", ".join(f"`{name}`" for name in cookies) if cookies else "—"
        post_type = f" ({post_mime})" if post_mime else ""
        row = (
            f"| {index} | `{method}` | `{display_url}` | {status} | "
            f"`{mime}` | {field_text}{post_type} | {cookie_text} | {redirect} |"
        )
        rows.append(row)
        if is_potential_portal(entry, display_url):
            portal_rows.append(row)

    lines: list[str] = []
    lines.append("# HAR capture report")
    lines.append("")
    lines.append(
        "> Generated by `scripts/har-report.py`. Values are redacted, but **review before committing**."
    )
    lines.append("")
    lines.append(f"- Entries considered: **{len(rows)}**")
    lines.append(f"- Hosts: {', '.join(f'`{h}`' for h in sorted(hosts)) or '—'}")
    lines.append(
        f"- Cookie names seen: {', '.join(f'`{n}`' for n in sorted(cookie_name_set)) or '—'}"
    )
    lines.append(
        f"- Request field names seen: {', '.join(f'`{n}`' for n in sorted(field_name_set)) or '—'}"
    )
    lines.append("")
    lines.append("## All requests")
    lines.append("")
    lines.append(
        "| # | Method | URL (query values redacted) | Status | Response type | Request fields | Cookies set (names) | Redirect |"
    )
    lines.append("|---|---|---|---|---|---|---|---|")
    lines.extend(rows or ["| — | — | — | — | — | — | — | — |"])
    lines.append("")
    lines.append("## Potential portal requests")
    lines.append("")
    lines.append(
        "| # | Method | URL (query values redacted) | Status | Response type | Request fields | Cookies set (names) | Redirect |"
    )
    lines.append("|---|---|---|---|---|---|---|---|")
    lines.extend(portal_rows or ["| — | — | — | — | — | — | — | — |"])
    lines.append("")
    lines.append("## Next steps")
    lines.append("")
    lines.append("- Use this report to fill `docs/protocol-sophos.md` §2.")
    lines.append("- Confirm the exact login request method, path, field names and content type.")
    lines.append("- Note the success/failure messages from the raw capture, not from this report.")
    lines.append("- Sanitize fixtures with `scripts/sanitize-fixtures.sh` and review them manually.")
    lines.append("- Keep the raw HAR outside git; never commit it.")
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description="Sanitized HAR report for Phase 0")
    parser.add_argument("har", type=Path, help="path to a browser HAR file")
    parser.add_argument("--out", type=Path, help="write Markdown to this file instead of stdout")
    parser.add_argument("--host", help="only include hosts containing this substring")
    args = parser.parse_args()

    try:
        har = json.loads(args.har.read_text(encoding="utf-8"))
    except FileNotFoundError:
        print(f"error: HAR not found: {args.har}", file=sys.stderr)
        return 2
    except json.JSONDecodeError as exc:
        print(f"error: invalid JSON in {args.har}: {exc}", file=sys.stderr)
        return 2

    try:
        report = build_report(har, args.host)
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    if args.out:
        args.out.write_text(report, encoding="utf-8")
        print(f"wrote {args.out}")
    else:
        print(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
