#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT="${PORT:-8080}"
HOST="${HOST:-0.0.0.0}"

if [[ ! -f "$ROOT/web/dist/index.html" ]]; then
  echo "web/dist missing; building with Trunk..." >&2
  (cd "$ROOT" && trunk build --release)
fi

echo "Blockfolk offline preview:"
echo "  Local:   http://127.0.0.1:${PORT}/"
echo "  Network: http://<this-machine-ip>:${PORT}/"
exec python3 -m http.server "$PORT" --bind "$HOST" --directory "$ROOT/web/dist"
