#!/bin/bash
# Prepare a live end-to-end check of the extension in Zed:
# copies the fixture project to a temp dir, starts Godot headless with the
# language server (6005) and debug adapter (6006), and opens the project in a
# new Zed window. Stops Godot when this script exits (Ctrl+C).
#
# Usage: scripts/e2e_setup.sh            (GODOT=/path/to/godot to override)

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
GODOT="${GODOT:-godot}"
LSP_PORT="${LSP_PORT:-6005}"
DAP_PORT="${DAP_PORT:-6006}"

command -v "$GODOT" >/dev/null || { echo "Godot not found: $GODOT (set GODOT=...)" >&2; exit 1; }
command -v zed >/dev/null || { echo "zed CLI not found on PATH" >&2; exit 1; }
for port in "$LSP_PORT" "$DAP_PORT"; do
    if nc -z 127.0.0.1 "$port" 2>/dev/null; then
        echo "Port $port is already in use (Godot editor running?)" >&2
        exit 1
    fi
done

WORK="$(mktemp -d "${TMPDIR:-/tmp}/godot-e2e.XXXXXX")"
cp -R "$ROOT/tests/fixtures/godot_project/." "$WORK/"
echo "Fixture project: $WORK"

echo "Importing project..."
"$GODOT" --headless --editor --path "$WORK" --quit >/dev/null 2>&1 || true

"$GODOT" --headless --editor --path "$WORK" \
    --lsp-port "$LSP_PORT" --dap-port "$DAP_PORT" >"$WORK/godot.log" 2>&1 &
GODOT_PID=$!
trap 'kill "$GODOT_PID" 2>/dev/null || true' EXIT

for _ in $(seq 1 60); do
    nc -z 127.0.0.1 "$LSP_PORT" 2>/dev/null && break
    sleep 0.5
done
nc -z 127.0.0.1 "$LSP_PORT" 2>/dev/null || { echo "Godot LSP did not start, see $WORK/godot.log" >&2; exit 1; }
echo "Godot LSP on 127.0.0.1:$LSP_PORT, DAP on 127.0.0.1:$DAP_PORT (log: $WORK/godot.log)"

zed -n "$WORK"
echo "Opened in Zed. Run the checks in .aqk/scenarios/zed-e2e.yaml, then press Ctrl+C to stop Godot."
wait "$GODOT_PID"
