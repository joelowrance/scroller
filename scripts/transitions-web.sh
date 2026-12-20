#!/usr/bin/env bash
# Steps through the 1 -> 2, 2 -> 3 and 3 -> 4 Cabinet Transitions in headless
# Chromium and lays the stills out as slow sheets, one per Transition, in a
# new folder target/transitions/<timestamp>/ (1to2.png, 2to3.png, 3to4.png).
#
#   scripts/transitions-web.sh                    build dist/, serve it, capture
#   SMOKE_SKIP_BUILD=1 scripts/transitions-web.sh use the existing dist/
#   SCALE=0.1 scripts/transitions-web.sh          Transition speed (default 0.05)
#   QUERY='&gallery' scripts/transitions-web.sh   extra URL flags
#
# Needs what scripts/smoke-web.sh needs, plus Python 3 with Pillow.
set -euo pipefail
cd "$(dirname "$0")/.."

out=target/transitions/$(date +%Y%m%d-%H%M%S)
mkdir -p "$out/stills"

if [ ! -d tests/web/node_modules ]; then
  npm ci --prefix tests/web --no-audit --no-fund
fi
if [ -z "${SMOKE_SKIP_BUILD:-}" ]; then
  ./scripts/build-web.sh
fi
port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 -m http.server --bind 127.0.0.1 --directory dist "$port" >"$out/server.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
url="http://127.0.0.1:$port/"
for _ in $(seq 50); do
  curl -sf -o /dev/null "$url" && break
  sleep 0.1
done
node tests/web/transitions.mjs "$url" "$out/stills"
python3 scripts/transitions-sheet.py "$out"
