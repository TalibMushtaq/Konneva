#!/usr/bin/env bash
# Run the keyring edge cases in a disposable D-Bus session.
#
#   scripts/test-keyring-sessions.sh
#
# This never touches the real login keyring: it uses a temporary HOME,
# XDG_RUNTIME_DIR and private session bus. It starts and stops its own
# gnome-keyring-daemon and only kills daemons whose HOME matches the temp dir.
set -euo pipefail

if [[ "${KONNEVA_KEYRING_CHILD:-}" != "1" ]]; then
  exec dbus-run-session -- env KONNEVA_KEYRING_CHILD=1 bash "$0" "$@"
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/src-tauri"

unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME GNOME_KEYRING_CONTROL || true
export HOME="$(mktemp -d)"
export XDG_RUNTIME_DIR="$(mktemp -d)"
chmod 700 "$XDG_RUNTIME_DIR"

cleanup() {
  stop_keyring
  rm -rf "$HOME" "$XDG_RUNTIME_DIR"
}
trap cleanup EXIT

start_keyring() {
  eval "$(printf '\n' | gnome-keyring-daemon --unlock --components=secrets \
    --control-directory="$XDG_RUNTIME_DIR/keyring")"
  sleep 1
  unlock_default
}

stop_keyring() {
  for pid in $(pgrep -f 'gnome-keyring-daemon' || true); do
    if tr '\0' '\n' < "/proc/$pid/environ" 2>/dev/null | grep -qx "HOME=$HOME"; then
      kill "$pid" 2>/dev/null || true
    fi
  done
  sleep 1
}

default_collection() {
  gdbus call --session --dest org.freedesktop.secrets \
    --object-path /org/freedesktop/secrets \
    --method org.freedesktop.Secret.Service.ReadAlias default |
    sed -E "s/.*objectpath '([^']+)'.*/\1/"
}

unlock_default() {
  local path
  path="$(default_collection)"
  gdbus call --session --dest org.freedesktop.secrets \
    --object-path /org/freedesktop/secrets \
    --method org.freedesktop.Secret.Service.Unlock "['$path']" >/dev/null
  sleep 1
}

lock_all_collections() {
  local paths list
  paths="$(gdbus call --session --dest org.freedesktop.secrets \
    --object-path /org/freedesktop/secrets \
    --method org.freedesktop.DBus.Properties.Get \
    org.freedesktop.Secret.Service Collections |
    grep -o '/org/freedesktop/secrets/collection/[A-Za-z0-9_]*' | sort -u)"
  list="$(printf "'%s'," $paths)"
  list="[${list%,}]"
  gdbus call --session --dest org.freedesktop.secrets \
    --object-path /org/freedesktop/secrets \
    --method org.freedesktop.Secret.Service.Lock "$list" >/dev/null
}

echo "== missing Secret Service =="
DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/no-service-bus" \
  cargo test -p konneva-vault os_keyring_missing_or_locked_is_typed -- --ignored --nocapture

echo "== locked collection =="
start_keyring
lock_all_collections
cargo test -p konneva-vault os_keyring_missing_or_locked_is_typed -- --ignored --nocapture

echo "== recreated/orphaned keyring =="
stop_keyring
rm -rf "$HOME/.local/share/keyrings"
start_keyring
cargo test -p konneva-vault os_keyring_orphan_seed -- --ignored --nocapture
stop_keyring
rm -rf "$HOME/.local/share/keyrings"
start_keyring
cargo test -p konneva-vault os_keyring_orphan_recover -- --ignored --nocapture

echo "== keyring session checks passed =="
