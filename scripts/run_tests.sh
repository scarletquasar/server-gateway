#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

COMPOSE_FILE="docker-compose.redis.yml"

echo "Starting Redis via docker-compose ($COMPOSE_FILE)"
docker compose -f "$COMPOSE_FILE" up -d

echo "Waiting for Redis to become ready..."
for i in {1..20}; do
  if docker run --rm --network host redis:7-alpine redis-cli -h 127.0.0.1 ping >/dev/null 2>&1; then
    echo "Redis is reachable"
    break
  fi
  sleep 0.5
done

echo "Running cargo test (single-threaded)"
cargo test -- --test-threads=1
EXIT_CODE=$?

echo "Tearing down Redis"
docker compose -f "$COMPOSE_FILE" down

exit $EXIT_CODE
