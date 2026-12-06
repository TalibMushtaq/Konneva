#!/usr/bin/env python3
"""Synthetic Sophos-like captive portal for local Konneva development.

This is NOT a real Sophos portal and must never be used as protocol evidence.
It exists so the app can be exercised locally while Phase 0 capture is pending.

Only the Python standard library is used. The server binds to loopback by default.
"""

from __future__ import annotations

import argparse
import json
import time
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Iterable
from urllib.parse import parse_qs, urlparse

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_FIXTURES = REPO_ROOT / "docs" / "fixtures" / "sophos" / "synthetic"

CONTENT_TYPES = {
    ".html": "text/html; charset=utf-8",
    ".xml": "application/xml; charset=utf-8",
    ".txt": "text/plain; charset=utf-8",
}


class PortalConfig:
    def __init__(
        self,
        fixture_dir: Path,
        success_user: str,
        success_password: str,
        delay_ms: int,
    ) -> None:
        self.fixture_dir = fixture_dir
        self.success_user = success_user
        self.success_password = success_password
        self.delay_ms = delay_ms

    def fixture(self, name: str) -> bytes:
        path = self.fixture_dir / name
        if not path.is_file():
            raise FileNotFoundError(f"missing synthetic fixture: {path}")
        return path.read_bytes()

    def fixture_type(self, name: str) -> str:
        return CONTENT_TYPES.get(Path(name).suffix, "application/octet-stream")


def read_form(raw: bytes) -> dict[str, list[str]]:
    try:
        text = raw.decode("utf-8", errors="replace")
    except Exception:
        return {}
    return parse_qs(text, keep_blank_values=True)


def first(form: dict[str, list[str]], *names: str) -> str:
    for name in names:
        values = form.get(name)
        if values:
            return values[0]
    return ""


class Handler(BaseHTTPRequestHandler):
    server_version = "KonnevaSyntheticPortal/0.1"
    config: PortalConfig

    # Keep request logging free of bodies, credentials and cookies.
    def log_message(self, fmt: str, *args: object) -> None:
        print(f"[mock-portal] {self.address_string()} {fmt % args}", flush=True)

    def _send(
        self,
        status: int,
        body: bytes,
        content_type: str,
        extra_headers: Iterable[tuple[str, str]] = (),
    ) -> None:
        if self.config.delay_ms:
            time.sleep(self.config.delay_ms / 1000)
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Konneva-Synthetic", "true")
        for key, value in extra_headers:
            self.send_header(key, value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _send_fixture(
        self,
        name: str,
        status: int = HTTPStatus.OK,
        extra_headers: Iterable[tuple[str, str]] = (),
    ) -> None:
        body = self.config.fixture(name)
        self._send(status, body, self.config.fixture_type(name), extra_headers)

    def _send_json(self, status: int, payload: dict[str, object]) -> None:
        body = json.dumps(payload, indent=2).encode("utf-8")
        self._send(status, body, "application/json; charset=utf-8")

    def do_GET(self) -> None:  # noqa: N802 - http.server API
        path = urlparse(self.path).path

        if path in ("/", "/portal"):
            self._send_fixture("detect-portal.html")
        elif path == "/login":
            self._send_fixture("login-page.html")
        elif path == "/clean":
            self._send_fixture("detect-clean.html")
        elif path == "/expired":
            self._send_fixture("login-expired.html")
        elif path == "/unexpected":
            self._send_fixture("login-unexpected.html")
        elif path == "/login.xml":
            self._send_json(
                HTTPStatus.METHOD_NOT_ALLOWED,
                {"error": "login.xml expects POST in this synthetic portal"},
            )
        elif path == "/redirect-portal":
            self._send(
                HTTPStatus.FOUND,
                b"",
                "text/plain; charset=utf-8",
                [("Location", "/login")],
            )
        elif path == "/redirect-foreign":
            self._send(
                HTTPStatus.FOUND,
                b"",
                "text/plain; charset=utf-8",
                [("Location", "http://198.51.100.7/login")],
            )
        elif path == "/health":
            self._send_json(
                HTTPStatus.OK,
                {
                    "status": "ok",
                    "synthetic": True,
                    "fixtures": str(self.config.fixture_dir),
                },
            )
        else:
            self._send_json(HTTPStatus.NOT_FOUND, {"error": "not found"})

    def do_POST(self) -> None:  # noqa: N802 - http.server API
        path = urlparse(self.path).path
        if path not in ("/login.xml", "/login"):
            self._send_json(HTTPStatus.NOT_FOUND, {"error": "not found"})
            return

        length = int(self.headers.get("Content-Length", "0") or "0")
        raw = self.rfile.read(length) if length else b""
        form = read_form(raw)

        username = first(form, "username", "httpd_username")
        password = first(form, "password", "httpd_password")

        # Synthetic control users make failure paths easy to exercise.
        if username == "limit":
            self._send_fixture("login-session-limit.xml")
        elif username == "data":
            self._send_fixture("login-data-limit.xml")
        elif username == "unexpected":
            self._send_fixture("login-unexpected.html")
        elif username == "expired":
            self._send_fixture("login-expired.html")
        elif username == self.config.success_user and password == self.config.success_password:
            self._send_fixture(
                "login-success.xml",
                extra_headers=[
                    ("Set-Cookie", "konneva_mock_session=synthetic; HttpOnly; Path=/")
                ],
            )
        else:
            self._send_fixture("login-invalid.xml")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Synthetic Sophos-like portal")
    parser.add_argument("--host", default="127.0.0.1", help="bind address (default: loopback)")
    parser.add_argument("--port", type=int, default=8090, help="bind port (default: 8090)")
    parser.add_argument(
        "--fixture-dir",
        type=Path,
        default=DEFAULT_FIXTURES,
        help="directory containing synthetic fixtures",
    )
    parser.add_argument("--success-user", default="student", help="synthetic success username")
    parser.add_argument(
        "--success-password",
        default="correct-horse",
        help="synthetic success password",
    )
    parser.add_argument(
        "--delay-ms",
        type=int,
        default=0,
        help="artificial response delay in milliseconds (default: 0)",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    fixture_dir = args.fixture_dir.resolve()
    if not fixture_dir.is_dir():
        print(f"fixture directory not found: {fixture_dir}")
        return 2

    Handler.config = PortalConfig(
        fixture_dir=fixture_dir,
        success_user=args.success_user,
        success_password=args.success_password,
        delay_ms=max(0, args.delay_ms),
    )

    if args.host not in ("127.0.0.1", "localhost", "::1"):
        print("WARNING: binding to a non-loopback address exposes the synthetic portal.")
        print("         It contains no real credentials, but keep it local unless you must not.")

    server = ThreadingHTTPServer((args.host, args.port), Handler)
    print("Konneva synthetic portal (NOT a real Sophos portal)")
    print(f"  URL:      http://{args.host}:{args.port}/")
    print(f"  Fixtures: {fixture_dir}")
    print(f"  Success:  {args.success_user} / {args.success_password}")
    print("  Control users: limit, data, unexpected, expired")
    print("  Stop with Ctrl+C")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping synthetic portal.")
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
