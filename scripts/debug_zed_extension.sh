#!/bin/bash

echo "🔍 Debugging Zed Godot Extension"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Platform-specific Zed paths
case "$(uname -s)" in
    Darwin)
        ZED_EXTENSIONS_DIR="$HOME/Library/Application Support/Zed/extensions/installed"
        ZED_LOG="$HOME/Library/Logs/Zed/Zed.log"
        ;;
    Linux)
        ZED_EXTENSIONS_DIR="$HOME/.config/zed/extensions/installed"
        ZED_LOG="${XDG_DATA_HOME:-$HOME/.local/share}/zed/logs/Zed.log"
        ;;
    *)
        echo "Unsupported platform: $(uname -s)" >&2
        exit 1
        ;;
esac

EXT_DIR="$ZED_EXTENSIONS_DIR/godot-enhanced"

# 1. Check symlink
echo "1️⃣  Extension Symlink:"
if [ -L "$EXT_DIR" ]; then
    echo -e "   ${GREEN}✓${NC} Symlink existiert"
    echo "   → $(readlink "$EXT_DIR")"
else
    echo -e "   ${RED}✗${NC} Symlink fehlt! ($EXT_DIR)"
fi
echo ""

# 2. Check extension.toml
echo "2️⃣  Extension Configuration:"
if [ -f "$EXT_DIR/extension.toml" ]; then
    echo -e "   ${GREEN}✓${NC} extension.toml gefunden"
    echo "   ID: $(grep '^id' "$EXT_DIR/extension.toml" | cut -d'"' -f2)"
    echo "   Name: $(grep '^name' "$EXT_DIR/extension.toml" | cut -d'"' -f2)"
else
    echo -e "   ${RED}✗${NC} extension.toml fehlt!"
fi
echo ""

# 3. Check language configs
echo "3️⃣  Language Configurations:"
langs=("gdscript" "gdshader" "godot_resource")
for lang in "${langs[@]}"; do
    config="$EXT_DIR/languages/$lang/config.toml"
    if [ -f "$config" ]; then
        lang_name=$(grep '^name' "$config" | cut -d'"' -f2)
        echo -e "   ${GREEN}✓${NC} $lang → $lang_name"
    else
        echo -e "   ${RED}✗${NC} $lang/config.toml fehlt!"
    fi
done
echo ""

# 4. Check highlights
echo "4️⃣  Syntax Highlighting Files:"
for lang in "${langs[@]}"; do
    highlights="$EXT_DIR/languages/$lang/highlights.scm"
    if [ -f "$highlights" ]; then
        lines=$(wc -l < "$highlights")
        echo -e "   ${GREEN}✓${NC} $lang/highlights.scm ($lines lines)"
    else
        echo -e "   ${RED}✗${NC} $lang/highlights.scm fehlt!"
    fi
done
echo ""

# 5. Check grammars, LSP, and DAP in extension.toml
echo "5️⃣  Extension Manifest Sections:"
extension_toml="$EXT_DIR/extension.toml"
if [ -f "$extension_toml" ]; then
    for section in "language_servers.gdscript" "debug_adapters.godot" "grammars.gdscript" "grammars.gdshader" "grammars.godot_resource"; do
        if grep -q "$section" "$extension_toml"; then
            echo -e "   ${GREEN}✓${NC} [$section] definiert"
        else
            echo -e "   ${RED}✗${NC} [$section] fehlt!"
        fi
    done
else
    echo -e "   ${RED}✗${NC} extension.toml nicht gefunden"
fi
echo ""

# 6. Check Zed process
echo "6️⃣  Zed Process:"
if pgrep -x "zed" > /dev/null; then
    echo -e "   ${GREEN}✓${NC} Zed läuft (PID: $(pgrep -x zed))"
else
    echo -e "   ${YELLOW}⚠${NC}  Zed läuft nicht"
fi
echo ""

# 7. Check Zed logs
echo "7️⃣  Recent Zed Logs:"
if [ -f "$ZED_LOG" ]; then
    echo -e "   ${GREEN}✓${NC} Log-Datei gefunden"
    echo ""
    echo "   Letzte 10 Zeilen mit 'godot' oder 'extension':"
    echo "   ────────────────────────────────────────────────"
    grep -i -E "(godot|extension)" "$ZED_LOG" | tail -10 || echo "   (keine relevanten Logs)"
else
    echo -e "   ${YELLOW}⚠${NC}  Keine Log-Datei gefunden"
fi
echo ""

# 8. Test file
echo "8️⃣  Test GDScript File:"
test_file="$EXT_DIR/tests/fixtures/test_gdscript.gd"
if [ -f "$test_file" ]; then
    echo -e "   ${GREEN}✓${NC} Test-Datei existiert"
    echo "   Pfad: $test_file"
else
    echo -e "   ${RED}✗${NC} Test-Datei fehlt!"
fi
echo ""

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "💡 Nächste Schritte:"
echo ""
echo "Falls 'Unknown' angezeigt wird:"
echo "1. Zed komplett beenden: killall -9 zed"
echo "2. Extension neu verlinken: ./scripts/install_to_zed.sh"
echo "3. Zed starten: zed"
echo "4. Warten (~5 Sek) während Grammatiken kompiliert werden"
echo "5. .gd Datei öffnen"
echo ""
echo "Falls weiterhin Probleme:"
echo "- Zed Log öffnen: Cmd+Shift+P → 'zed: open log'"
echo "- Nach 'error' oder 'godot' suchen"
echo ""
