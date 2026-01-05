#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
GO_DIR="$ROOT_DIR/go-cli"
ADDR="127.0.0.1"
PORT="4000"

is_server_running() {
  (echo > /dev/tcp/$ADDR/$PORT) >/dev/null 2>&1
}

if is_server_running; then
  echo "KV server already running on $ADDR:$PORT"
else
  echo "Starting KV server..."
  cargo run --quiet &

  RUST_PID=$!

  cleanup() {
    echo ""
    echo "Shutting down..."
    kill "$RUST_PID" 2>/dev/null || true
    wait "$RUST_PID" 2>/dev/null || true
  }
  trap cleanup INT TERM EXIT

  echo "Waiting for server to be ready..."
  for i in {1..30}; do
    if is_server_running; then
      echo "Server is ready."
      break
    fi
    sleep 0.2
  done
fi

echo "Starting CLI..."
cd "$GO_DIR"
go run .
