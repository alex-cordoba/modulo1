#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ADDR="${1:-127.0.0.1:9001}"

SERVER_PID=""

if command -v cargo >/dev/null 2>&1; then
  CARGO_BIN="$(command -v cargo)"
elif [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  CARGO_BIN="$HOME/.cargo/bin/cargo"
else
  echo "No se encontró cargo en PATH ni en ~/.cargo/bin/cargo" >&2
  exit 1
fi

cleanup() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" || true
  fi
}
trap cleanup EXIT

cd "$PROJECT_DIR"
"$CARGO_BIN" run --release --bin server -- "$ADDR" >/tmp/tcp_server.log 2>&1 &
SERVER_PID=$!
sleep 1
"$CARGO_BIN" run --release --bin client -- "$ADDR"
