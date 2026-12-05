#!/usr/bin/env bash
# Smoke-test the GDScript LSP TCP bridge (nc/ncat/socat) with a real JSON-RPC `initialize` request.
#
# Usage:
#   ./scripts/smoke_test_lsp.sh                 # Test against a running Godot editor (127.0.0.1:6005)
#   ./scripts/smoke_test_lsp.sh 127.0.0.1 6008  # Test against a custom host/port
#   ./scripts/smoke_test_lsp.sh --mock          # Self-contained test using a local mock LSP server

set -euo pipefail

MOCK_MODE=false
HOST="127.0.0.1"
PORT="6005"

if [ "${1:-}" = "--mock" ]; then
    MOCK_MODE=true
else
    HOST="${1:-127.0.0.1}"
    PORT="${2:-6005}"
fi

MOCK_PID=""
cleanup() {
    if [ -n "$MOCK_PID" ]; then
        kill "$MOCK_PID" 2>/dev/null || true
        wait "$MOCK_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT

if [ "$MOCK_MODE" = true ]; then
    if ! command -v python3 &>/dev/null; then
        echo "python3 is required for --mock mode" >&2
        exit 1
    fi

    PORT_FILE="$(mktemp)"
    python3 - "$PORT_FILE" <<'PYEOF' &
import json, socket, sys

port_file = sys.argv[1]
srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
srv.bind(("127.0.0.1", 0))
port = srv.getsockname()[1]
srv.listen(1)
with open(port_file, "w") as f:
    f.write(str(port))

srv.settimeout(5.0)
try:
    conn, _ = srv.accept()
    conn.settimeout(3.0)
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = conn.recv(4096)
        if not chunk:
            break
        data += chunk
    body = json.dumps({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {"capabilities": {"completionProvider": {}, "definitionProvider": True}},
    }).encode("utf-8")
    resp = f"Content-Length: {len(body)}\r\n\r\n".encode("ascii") + body
    conn.sendall(resp)
    conn.close()
finally:
    srv.close()
PYEOF
    MOCK_PID=$!

    for _ in $(seq 1 30); do
        if [ -s "$PORT_FILE" ]; then
            PORT="$(cat "$PORT_FILE")"
            break
        fi
        sleep 0.1
    done
    rm -f "$PORT_FILE"

    if [ -z "$PORT" ] || [ "$PORT" = "6005" ]; then
        echo "Failed to start mock LSP server" >&2
        exit 1
    fi
fi

PAYLOAD='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}'
CONTENT_LENGTH=${#PAYLOAD}
MESSAGE=$(printf 'Content-Length: %d\r\n\r\n%s' "$CONTENT_LENGTH" "$PAYLOAD")

send_request() {
    if command -v nc &>/dev/null; then
        printf '%s' "$MESSAGE" | nc -w 3 "$HOST" "$PORT" 2>/dev/null || true
    elif command -v ncat &>/dev/null; then
        printf '%s' "$MESSAGE" | ncat -w 3 "$HOST" "$PORT" 2>/dev/null || true
    elif command -v socat &>/dev/null; then
        printf '%s' "$MESSAGE" | socat -T 3 STDIO "TCP:${HOST}:${PORT}" 2>/dev/null || true
    else
        echo "No nc, ncat, or socat found on PATH" >&2
        exit 1
    fi
}

echo "Testing GDScript LSP TCP handshake on ${HOST}:${PORT}..."
RESPONSE="$(send_request)"

if printf '%s' "$RESPONSE" | grep -q '"capabilities"'; then
    echo "✓ LSP initialize handshake succeeded on ${HOST}:${PORT}"
    exit 0
else
    echo "✗ No valid LSP initialize response from ${HOST}:${PORT}" >&2
    if [ "$MOCK_MODE" = false ]; then
        echo "  Hint: Start Godot Editor with the fixture project:" >&2
        echo "    godot tests/fixtures/godot_project/project.godot" >&2
        echo "  Ensure Editor Settings -> Network -> Language Server is enabled on ${HOST}:${PORT}." >&2
    fi
    exit 1
fi
