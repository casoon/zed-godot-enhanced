#!/bin/bash
# Validate repository structure and build status.

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0

pass() { PASSED=$((PASSED+1)); echo -e "${GREEN}✓${NC} $1"; }
fail() { FAILED=$((FAILED+1)); echo -e "${RED}✗${NC} $1"; }
warn() { echo -e "${YELLOW}⚠${NC}  $1"; }

echo "=== Phase 1: File structure ==="

for f in \
    extension.toml Cargo.toml README.md src/gdscript.rs \
    languages/gdscript/config.toml languages/gdscript/highlights.scm \
    languages/gdscript/indents.scm languages/gdscript/outline.scm \
    languages/gdscript/brackets.scm languages/gdscript/injections.scm \
    languages/gdscript/overrides.scm languages/gdscript/embedding.scm \
    languages/gdshader/config.toml languages/gdshader/highlights.scm \
    languages/gdshader/outline.scm languages/gdshader/brackets.scm \
    languages/gdshader/indents.scm languages/gdshader/tags.scm \
    languages/gdshader/overrides.scm languages/gdshader/embedding.scm \
    languages/godot_resource/config.toml \
    languages/godot_resource/outline.scm languages/godot_resource/brackets.scm \
    languages/godot_resource/indents.scm languages/godot_resource/textobjects.scm \
    languages/godot_resource/overrides.scm languages/godot_resource/embedding.scm \
    debug_adapter_schemas/godot.json \
    tests/fixtures/test_gdscript.gd \
    tests/fixtures/godot_project/project.godot \
    tests/fixtures/godot_project/main.tscn \
    tests/fixtures/godot_project/main.gd \
    scripts/smoke_test_lsp.sh
do
    if [ -f "$f" ]; then pass "$f"; else fail "$f missing"; fi
done

echo ""
echo "=== Phase 2: Manifest & JSON validity ==="

for section in \
    "\[language_servers\.gdscript\]" \
    "\[language_servers\.gdshader\]" \
    "\[debug_adapters\.godot\]" \
    "\[debug_locators\.godot\]" \
    "\[grammars\.gdscript\]" \
    "\[grammars\.gdshader\]" \
    "\[grammars\.godot_resource\]"
do
    if grep -q "$section" extension.toml; then
        pass "extension.toml contains $section"
    else
        fail "extension.toml missing $section"
    fi
done

if command -v python3 &>/dev/null; then
    if python3 - <<'PYEOF'
import glob, sys

errors = []
for path in sorted(glob.glob("languages/*/*.scm")):
    with open(path, "r", encoding="utf-8") as f:
        text = f.read()
    stack = []
    in_str = False
    escape = False
    line = 1
    i = 0
    while i < len(text):
        ch = text[i]
        if ch == "\n":
            line += 1
        if in_str:
            if escape:
                escape = False
            elif ch == "\\":
                escape = True
            elif ch == '"':
                in_str = False
        else:
            if ch == ";":
                while i < len(text) and text[i] != "\n":
                    i += 1
                continue
            elif ch == '"':
                in_str = True
            elif ch in "([":
                stack.append((ch, line))
            elif ch in ")]":
                expected = "(" if ch == ")" else "["
                if not stack or stack[-1][0] != expected:
                    errors.append(f"{path}:{line}: unexpected '{ch}'")
                else:
                    stack.pop()
        i += 1
    if in_str:
        errors.append(f"{path}: unterminated string literal")
    for opener, open_line in stack:
        errors.append(f"{path}:{open_line}: unclosed '{opener}'")

if errors:
    for err in errors:
        print(err, file=sys.stderr)
    sys.exit(1)
PYEOF
    then
        pass "All .scm Tree-sitter queries have balanced S-expression syntax"
    else
        fail "One or more .scm Tree-sitter queries have syntax errors"
    fi
else
    warn "python3 not installed, skipping .scm syntax check"
fi

if command -v jq &>/dev/null; then
    if jq empty debug_adapter_schemas/godot.json 2>/dev/null; then
        pass "debug_adapter_schemas/godot.json is valid JSON"
    else
        fail "debug_adapter_schemas/godot.json is invalid JSON"
    fi
else
    warn "jq not installed, skipping JSON validation"
fi

echo ""
echo "=== Phase 3: Rust tests ==="

if command -v cargo &>/dev/null; then
    if cargo test 2>&1 | grep -q "test result: ok"; then
        pass "cargo test"
    else
        fail "cargo test"
    fi
else
    warn "cargo not installed, skipping"
fi

echo ""
echo "=== Phase 4: WASM extension build ==="

if command -v cargo &>/dev/null; then
    if rustup target list --installed 2>/dev/null | grep -q "wasm32-wasip1"; then
        if cargo build --release --target wasm32-wasip1 2>&1 | grep -q "Finished"; then
            pass "WASM build (wasm32-wasip1)"
        else
            fail "WASM build failed"
        fi
    else
        warn "wasm32-wasip1 target not installed — run: rustup target add wasm32-wasip1"
        FAILED=$((FAILED+1))
    fi
else
    warn "cargo not installed, skipping WASM build"
fi

echo ""
echo "=== Summary ==="
TOTAL=$((PASSED+FAILED))
echo "Passed: $PASSED / $TOTAL"

if [ "$FAILED" -gt 0 ]; then
    echo -e "${RED}$FAILED check(s) failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All checks passed.${NC}"
fi
