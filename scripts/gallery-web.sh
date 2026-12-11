#!/usr/bin/env bash
# Screenshots a Cabinet's debug enemy gallery in headless Chromium (Cabinet 1
# by default, or 2 or 3). Each run goes to a new folder,
# target/gallery/<timestamp>/.
#
#   scripts/gallery-web.sh                 build dist/, serve it, screenshot
#   scripts/gallery-web.sh 2               the same for Cabinet 2's gallery
#   GALLERY_QUERY=maze scripts/gallery-web.sh 2   the maze chase's (#233)
#   scripts/gallery-web.sh 3               the same for Cabinet 3's gallery
#   SMOKE_SKIP_BUILD=1 scripts/gallery-web.sh   use the existing dist/
#
# Needs what scripts/smoke-web.sh needs.
set -euo pipefail
cd "$(dirname "$0")/.."
cabinet=${1:-1}
case "$cabinet" in
  1 | 3) script=gallery.mjs ;;
  2) case "${GALLERY_QUERY:-}" in
       *maze*) script=gallery.mjs ;;
       *) script=gallery2.mjs ;;
     esac ;;
  *) echo "usage: scripts/gallery-web.sh [1|2|3]" >&2; exit 2 ;;
esac

out=target/gallery/$(date +%Y%m%d-%H%M%S)
mkdir -p "$out"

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
node "tests/web/$script" "$url" "$out" "$cabinet"
