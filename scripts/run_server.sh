#!/usr/bin/env bash
set -euo pipefail

# Run the server gateway using the example config by default.
# Usage:
#   ./scripts/run_server.sh                # uses server.example.json
#   ./scripts/run_server.sh myconfig.json  # use specified file
#   ./scripts/run_server.sh --config=path  # pass through flags

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

# Default config file relative to repo root
DEFAULT_CONFIG="server.example.json"

if [ $# -eq 0 ]; then
  # no args -> use default config
  ARGS=(--config "$DEFAULT_CONFIG")
else
  # If first arg looks like a flag (starts with --), pass all args through.
  if [[ "$1" == --* ]]; then
    ARGS=("$@")
  else
    # treat first positional arg as config path
    ARGS=(--config "$1")
  fi
fi

# Prefer the compiled binary if present
BIN_PATH="./target/debug/server-gateway"
if [ -x "$BIN_PATH" ]; then
  echo "Running compiled binary: $BIN_PATH ${ARGS[*]}"
  exec "$BIN_PATH" "${ARGS[@]}"
else
  echo "Compiled binary not found. Running via cargo (will build if needed): cargo run -- ${ARGS[*]}"
  exec cargo run -- "${ARGS[@]}"
fi
