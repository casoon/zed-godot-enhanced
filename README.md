# Zed Godot Enhanced Extension

Enhanced Godot Engine support for Zed Editor, building on [GDQuest's zed-gdscript](https://github.com/GDQuest/zed-gdscript) with richer editor integration, native Zed Debug UI support, syntax-highlighted completion/symbol labels, Godot scene outlines, and automated CI/test validation.

[![Version](https://img.shields.io/badge/version-1.1.0-blue.svg)](https://github.com/casoon/zed-godot-enhanced)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

---

## What's Enhanced Over Upstream (`GDQuest/zed-gdscript`)

| Feature | `zed-godot-enhanced` | `GDQuest/zed-gdscript` |
|---------|----------------------|------------------------|
| Syntax-highlighted autocomplete & symbol labels (`label_for_completion` / `label_for_symbol`) | Yes | No |
| Native Zed Debug UI support (`dap_config_to_scenario`) & Task Locator (`dap_locator_create_scenario`) | Yes | No |
| Auto-resolve missing or relative subfolder `project` paths in DAP | Yes | No |
| `.tscn` / `.tres` / `.godot` Outline (`languages/godot_resource/outline.scm`) | Yes | No |
| `class_name` in GDScript Outline | Yes | No |
| `lsp.gdscript.settings` (`host`/`port`), workspace config forwarding & `socat` fallback | Yes | No |
| Strict IPv4 & port validation + full Godot DAP launch flags schema | Yes | Partial |
| Automated Rust unit tests (`cargo test`), `.scm` query checks, LSP mock smoke test & GitHub Actions CI | 24 tests + CI | No |
| Published in the official Zed Extension Registry (battle-tested in production) | No (local dev extension, E2E pending) | Yes |

---

## Status

| Area | Current state |
|------|---------------|
| Extension manifest | Complete (`[language_servers.gdscript]`, `[debug_adapters.godot]`, `[debug_locators.godot]`, 3 grammars) |
| Rust extension code | Complete, builds cleanly for native & `wasm32-wasip1` |
| GDScript LSP | Supports `binary.path`/`arguments`/`env`, `settings.host`/`port`, `nc`/`ncat`/`socat` fallback, workspace config & init options |
| Completion & Symbol labels | Implemented (`label_for_completion` & `label_for_symbol`) with Tree-sitter highlighting |
| Godot debug adapter | Full `get_dap_binary`, `dap_request_kind`, `dap_config_to_scenario`, `dap_locator_create_scenario`, subfolder `project` resolution, full DAP JSON schema |
| Tree-sitter language files | GDScript (`.gd`), GDShader (`.gdshader`, `.gdshaderinc`), Godot Resource (`.tres`, `.tscn`, `.godot`, `.import`, `.gdextension`) + outlines |
| Tests | 24 unit tests (`cargo test`) + 31/31 `scripts/validate.sh` checks + `scripts/smoke_test_lsp.sh --mock` |
| CI | GitHub Actions workflow (`fmt`, `clippy -D warnings`, `test`, WASM build, `validate.sh`, LSP mock smoke test) |
| Live E2E validation | Manual smoke test in live Zed + Godot still tracked in [#8](https://github.com/casoon/zed-godot-enhanced/issues/8) |

---

## Features

### Implemented
- **GDScript Language Server integration** — connects to Godot's LSP via `nc`, `ncat`, or `socat` fallback, supports `lsp.gdscript.settings` (`host`/`port`), `binary.path`/`arguments`/`env`, plus workspace configuration and initialization options forwarding
- **Syntax-highlighted completion & symbol labels** — `label_for_completion` and `label_for_symbol` render GDScript functions, methods, classes, enums, constants, variables, signals, and keywords with Tree-sitter highlighting
- **Godot Debug Adapter, Debug UI & Task Locator** — `get_dap_binary`, `dap_request_kind`, `dap_config_to_scenario`, and `dap_locator_create_scenario`, with automatic workspace/subfolder `project` resolution and strict IPv4/port validation
- **Syntax highlighting & outlines** — GDScript (`.gd`, incl. `class_name` in outline), GDShader (`.gdshader`, `.gdshaderinc`), and Godot Resource (`.tres`, `.tscn`, `.godot`, `.import`, `.gdextension`, incl. scene/resource outline)
- **Local validation & smoke testing** — `scripts/validate.sh` checks structure, manifest sections, `.scm` S-expression syntax, 24 Rust unit tests, and `wasm32-wasip1` WASM build; `scripts/smoke_test_lsp.sh` verifies the JSON-RPC LSP TCP handshake
- **CI** — GitHub Actions runs `fmt`, `clippy -D warnings`, `cargo test`, WASM build, `validate.sh`, and `smoke_test_lsp.sh --mock` on every push

### Not yet proven release-ready
- End-to-end extension loading in Zed
- LSP autocomplete, hover, and go-to-definition against a running Godot project
- Debug launch/attach behavior
- Zed-compatible WebAssembly artifact verified to load in Zed

---

## Requirements

- **Zed Editor** (latest version)
- **Godot Engine** 3.x or 4.x
- **Netcat or Socat** (`nc`, `ncat`, or `socat`) for LSP communication
- **Rust** with `wasm32-wasip1` target (`rustup target add wasm32-wasip1`)

### Installing Netcat

```bash
# macOS
brew install netcat

# Ubuntu/Debian
sudo apt install netcat

# Fedora
sudo dnf install nmap-ncat
```

---

## Installation

This extension is not published in the Zed extension registry. Install as a local dev extension:

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
cd zed-godot-enhanced

rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

Then in Zed: **Extensions → Install Dev Extension…** and select this directory.

- macOS managed path: `~/Library/Application Support/Zed/extensions/installed/`
- Linux managed path: `~/.config/zed/extensions/installed/`

See [INSTALL_STEPS.md](INSTALL_STEPS.md) and [MANUAL_INSTALL.md](MANUAL_INSTALL.md) for details.

---

## Configuration

### 1. Enable Godot Language Server

In **Godot Editor**:
1. `Editor → Editor Settings → Network → Language Server`
2. ✅ Enable "Enable Language Server"
3. Host: `127.0.0.1`
4. Port: `6005` (default)

### 2. Configure Zed

Add to your `~/.config/zed/settings.json` (optional — defaults to `127.0.0.1:6005` using `nc`/`ncat`/`socat`):

```json
{
  "lsp": {
    "gdscript": {
      "settings": {
        "host": "127.0.0.1",
        "port": 6005
      }
    }
  },
  "languages": {
    "GDScript": {
      "tab_size": 4,
      "hard_tabs": false,
      "formatter": {
        "external": {
          "command": "gdscript-formatter",
          "arguments": []
        }
      }
    }
  }
}
```

You can also override `lsp.gdscript.binary` (`path`, `arguments`, `env`) directly if needed.

#### Headless language server (no Godot editor window)

With `headless` on, the extension starts Godot itself as a windowless language server (`godot --headless --editor --lsp-port <port>`) when nothing listens on the port yet, and stops it when Zed shuts the server down. If a Godot editor is already running on that port, it connects to it as usual.

```json
{
  "lsp": {
    "gdscript": {
      "settings": {
        "headless": true,
        "godot_path": "/Applications/Godot.app/Contents/MacOS/Godot",
        "project": "."
      }
    }
  }
}
```

- `godot_path`: optional when `godot` or `godot4` is on your `PATH`.
- `project`: Godot project folder, absolute or relative to the workspace root (default: the root).
- The first start of a project imports it and can take a few seconds. Not available on Windows yet.

### 3. Open Files in Zed from Godot

In **Godot Editor**:
1. `Editor → Editor Settings → Text Editor → External`
2. ✅ Enable "Use External Editor"
3. **Exec Path**: `/Applications/Zed.app/Contents/MacOS/zed`
4. **Exec Flags**: `{project} {file}:{line}:{col}`

---

## Debugging

Create `.zed/debug.json` in your project root:

```json
[
  {
    "adapter": "godot",
    "label": "Godot (Launch)",
    "request": "launch"
  },
  {
    "adapter": "godot",
    "label": "Godot (Attach)",
    "request": "attach"
  }
]
```

Press `F4` to start debugging session.

`scene` accepts `"main"` (default), a scene path such as `"res://levels/level_1.tscn"`, or `"current"`. `"current"` is the scene open in the Godot editor, not the file open in Zed; to debug a specific scene, give its path.

To keep the game window from opening while you debug, pass `--headless` to the game with `"playArgs": ["--headless"]` (`additional_options` does not reach the game).

Launching, breakpoints, stepping and member variables were verified with Zed 1.31 and Godot 4.7. Godot's debug adapter does not send local variables, so the **Locals** scope stays empty.

### Run buttons

`.tscn` files show a ▶ on the `[gd_scene …]` line and scripts show one on their `extends` line. It offers **Godot: run scene** (the open scene) and **Godot: run project** (the main scene); both run `godot --path <workspace root>`, so the workspace root must be the Godot project. To change the command, add a task with the tag `godot-scene` or `godot-project` to `.zed/tasks.json`.

---

## Features in Detail

### Language Server Protocol (LSP)

The extension starts `nc`/`ncat` (or falls back to `socat`) against Godot's language server on `127.0.0.1:6005` by default. In practice, the following editor features depend on a running Godot editor with the language server enabled:

**Autocomplete:**
- Classes, methods, properties
- Godot API references
- Project-specific symbols
- Built-in constants

**Go to Definition:**
- `Cmd+Click` on symbols
- Jump to class/function definitions

**Hover Information:**
- API documentation
- Type information
- Parameter hints

**Engine documentation:** in Godot, open **Editor Settings → Network → Language Server** and turn on **Show Native Symbols in Editor**. Then run `editor: go to declaration` on an engine symbol (for example `Node2D`) in Zed, and Godot opens its documentation page. `editor: go to definition` does not open engine docs.

### Syntax Highlighting

- **Keywords**: `class`, `extends`, `func`, `var`, `signal`
- **Built-ins**: `Vector2`, `Node`, `Input`
- **Comments**: Single and multi-line
- **Strings**: String interpolation
- **Numbers**: Int, float, hex, binary

### Code Formatting

Formatting is not part of the extension; Zed runs an external formatter that reads GDScript on stdin and writes the result to stdout. Set it under `languages.GDScript.formatter.external` in `settings.json` and make sure the command is on your `PATH`.

**[GDScript Formatter](https://gdquest.com/library/gdscript_formatter/)** (GDQuest, Rust, built on the same tree-sitter grammar as this extension). Download a binary from its [releases](https://github.com/GDQuest/GDScript-formatter/releases) and name it `gdscript-formatter`:

```json
"languages": {
  "GDScript": {
    "formatter": { "external": { "command": "gdscript-formatter", "arguments": [] } }
  }
}
```

Add `"--use-spaces"` to `arguments` if your project indents with spaces.

**gdformat** ([GDScript Toolkit](https://github.com/Scony/godot-gdscript-toolkit), Python, `pip install gdtoolkit`):

```json
"languages": {
  "GDScript": {
    "formatter": { "external": { "command": "gdformat", "arguments": ["-"] } }
  }
}
```

[gdck](https://github.com/eth0net/gdck) is a Rust reimplementation of GDScript Toolkit (`gdck format`, `gdck lint`) if you want the same rules without Python.

Turn on `"format_on_save": "on"` to format when saving.

---

## Testing & Validation

```bash
# Repository structure, manifest sections, .scm syntax, tests, and WASM build
./scripts/validate.sh

# Unit tests only (24 tests)
cargo test

# Self-contained LSP TCP handshake smoke test (mock server)
./scripts/smoke_test_lsp.sh --mock

# Live LSP handshake against a running Godot editor (default 127.0.0.1:6005)
./scripts/smoke_test_lsp.sh
```

`scripts/validate.sh` checks file structure, `extension.toml` sections, balanced `.scm` Tree-sitter queries, JSON schema validity, `cargo test`, and the `wasm32-wasip1` WASM build. The CI workflow runs the same checks plus `scripts/smoke_test_lsp.sh --mock` automatically.

### Release-readiness checklist

- [ ] Extension loads in Zed
- [ ] GDScript files recognized
- [ ] LSP connection established
- [ ] Autocomplete works
- [ ] Syntax highlighting correct
- [ ] Debugging functional
- [ ] Formatting works
- [ ] Zed-compatible WebAssembly artifact verified to load in Zed
- [x] Automated tests added (`cargo test`)
- [x] CI workflow passing

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, build, and workflow instructions.

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
cd zed-godot-enhanced

rustup target add wasm32-wasip1
cargo test
./scripts/validate.sh
```

---

## Documentation

The repository currently contains these docs:

- [Quickstart](QUICKSTART.md)
- [Manual install notes](MANUAL_INSTALL.md)
- [Install steps](INSTALL_STEPS.md)
- [Testing guide](TESTING_GUIDE.md)
- [Project summary](PROJECT_SUMMARY.md)
- [TODO](TODO.md)

---

## Credits

Based on [GDQuest's zed-gdscript](https://github.com/GDQuest/zed-gdscript) extension.

**Original Authors:**
- Mark Brand (@grndctrl)
- Richard Taylor (@moomerman)
- Radu Gafita (@radugaf)
- Nathan Lovato (@NathanLovato)
- Artemy Fedotov (@catlovescpp)

**Enhanced by:**
- Jörn Seidel (@casoon)

---

## License

MIT License - see [LICENSE](LICENSE) file.

---

## Links

- **GitHub**: https://github.com/casoon/zed-godot-enhanced
- **Issues**: https://github.com/casoon/zed-godot-enhanced/issues
- **Zed Editor**: https://zed.dev
- **Godot Engine**: https://godotengine.org

---

## Roadmap

- [x] Correct README and project status claims
- [x] Document Zed local extension install path (macOS + Linux)
- [x] Add real automated tests (`cargo test`)
- [x] Add CI workflow (fmt, clippy, test, WASM build)
- [x] CONTRIBUTING.md and install documentation
- [ ] Verify WebAssembly artifact loads in Zed
- [ ] LSP and debug end-to-end smoke validation

---

Made for the Godot and Zed community.
