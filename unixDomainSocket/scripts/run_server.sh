#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOCKET_PATH="${1:-/tmp/latencia_uds.sock}"

if command -v cargo >/dev/null 2>&1; then
  CARGO_BIN="$(command -v cargo)"
elif [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  CARGO_BIN="$HOME/.cargo/bin/cargo"
else
  echo "No se encontró cargo en PATH ni en ~/.cargo/bin/cargo" >&2
  exit 1
fi

cd "$PROJECT_DIR"
"$CARGO_BIN" run --release --bin server -- "$SOCKET_PATH"
