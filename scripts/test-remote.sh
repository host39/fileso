#!/usr/bin/env bash
# Runs the tests of `packages/remote` against real SMB, SFTP, FTP and WebDAV servers in a container.
set -euo pipefail

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NAME="fileso-remote-test-$$"

docker build -q -t fileso-remote-test packages/remote/tests/servers
trap 'docker rm -f "$NAME" >/dev/null 2>&1 || true' EXIT
# The passive ports of FTP are among them.
docker run -d --name "$NAME" \
  -p 127.0.0.1:2100-2160:2100-2160 -p 127.0.0.1:2222:2222 -p 127.0.0.1:4450:4450 \
  -p 127.0.0.1:8081:8081 -p 127.0.0.1:8444:8444 fileso-remote-test >/dev/null

for _ in $(seq 1 100); do
  docker logs "$NAME" 2>&1 | grep -q "Servers are ready." && break
  sleep 0.2
done
if ! docker logs "$NAME" 2>&1 | grep -q "Servers are ready."; then
  docker logs "$NAME" >&2
  exit 1
fi

cargo test -p fileso-remote --features server-tests --test servers
