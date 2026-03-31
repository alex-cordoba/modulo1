#!/usr/bin/env bash
set -euo pipefail

BASE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UDS_DIR="$BASE_DIR/unixDomainSocket"
TCP_DIR="$BASE_DIR/TCPLoopback"

UDS_SOCKET="${UDS_SOCKET:-/tmp/latencia_uds.sock}"
TCP_ADDR="${TCP_ADDR:-127.0.0.1:9001}"

UDS_PID=""
TCP_PID=""

if command -v cargo >/dev/null 2>&1; then
  CARGO_BIN="$(command -v cargo)"
elif [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  CARGO_BIN="$HOME/.cargo/bin/cargo"
else
  echo "No se encontró cargo en PATH ni en ~/.cargo/bin/cargo" >&2
  exit 1
fi

cleanup() {
  if [[ -n "$UDS_PID" ]] && kill -0 "$UDS_PID" 2>/dev/null; then
    kill "$UDS_PID" || true
  fi
  if [[ -n "$TCP_PID" ]] && kill -0 "$TCP_PID" 2>/dev/null; then
    kill "$TCP_PID" || true
  fi
  rm -f "$UDS_SOCKET" || true
}
trap cleanup EXIT

echo "== Benchmark UDS =="
pushd "$UDS_DIR" >/dev/null
"$CARGO_BIN" run --release --bin server -- "$UDS_SOCKET" >/tmp/uds_server.log 2>&1 &
UDS_PID=$!
sleep 1
"$CARGO_BIN" run --release --bin client -- "$UDS_SOCKET"
kill "$UDS_PID" || true
popd >/dev/null
rm -f "$UDS_SOCKET" || true
UDS_PID=""

echo
echo "== Benchmark TCP Loopback =="
pushd "$TCP_DIR" >/dev/null
"$CARGO_BIN" run --release --bin server -- "$TCP_ADDR" >/tmp/tcp_server.log 2>&1 &
TCP_PID=$!
sleep 1
"$CARGO_BIN" run --release --bin client -- "$TCP_ADDR"
kill "$TCP_PID" || true
popd >/dev/null
TCP_PID=""

echo
echo "Benchmark completo finalizado."
