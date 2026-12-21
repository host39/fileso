#!/usr/bin/env bash
# Runs the Bruno collection against an API of its own, with `apps/api/.env.local`, a free port, and
# shares in a temporary folder.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PORT="${BRUNO_PORT:-3092}"
BASE_URL="http://localhost:$PORT"
RUN_DIR="$(mktemp -d)"
ENV_FILE="apps/api/.env.local"

api_pid=""
cleanup() {
  if [[ -n "$api_pid" ]]; then
    kill "$api_pid" 2>/dev/null || true
    wait "$api_pid" 2>/dev/null || true
  fi
  rm -rf -- "$RUN_DIR"
}
trap cleanup EXIT

if [[ -z "${BRUNO_API_EXECUTABLE:-}" ]]; then
  cargo build -q -p fileso-api --bin server
  BRUNO_API_EXECUTABLE="${CARGO_TARGET_DIR:-target}/debug/server"
fi
"$BRUNO_API_EXECUTABLE" setup "$ENV_FILE"

mkdir "$RUN_DIR/open" "$RUN_DIR/archive" "$RUN_DIR/private"
echo -n "0123456789" >"$RUN_DIR/archive/digits.txt"
cat >"$RUN_DIR/shares.toml" <<TOML
[[share]]
name = "open"
path = "$RUN_DIR/open"
access = "read_write"
networks = ["127.0.0.0/8", "::1/128"]

[[share]]
name = "archive"
path = "$RUN_DIR/archive"
networks = ["127.0.0.0/8", "::1/128"]

[[share]]
name = "private"
path = "$RUN_DIR/private"
TOML

HOST=127.0.0.1 PORT="$PORT" SHARES_FILE="$RUN_DIR/shares.toml" \
  bash scripts/with-env.sh "$ENV_FILE" "$BRUNO_API_EXECUTABLE" >"$RUN_DIR/api.log" 2>&1 &
api_pid=$!

for _ in $(seq 1 50); do
  curl -sf "$BASE_URL/health" >/dev/null && break
  sleep 0.2
done
if ! curl -sf "$BASE_URL/health" >/dev/null || ! kill -0 "$api_pid"; then
  echo "scripts.test-bruno.api-not-ready $BASE_URL" >&2
  tail -n 20 "$RUN_DIR/api.log" >&2
  exit 1
fi

cd apps/api/tests/bruno
"$ROOT/node_modules/.bin/bru" run --env development --env-var "baseUrl=$BASE_URL"
