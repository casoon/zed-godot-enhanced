# Contributing

## Prerequisites

- Rust stable toolchain (`rustup default stable`)
- WASM target for the build check in `scripts/validate.sh` and CI:
  `rustup target add wasm32-wasip1`. Zed itself compiles the extension for `wasm32-wasip2`
  when you install it and adds that target through rustup on its own.
- Optional: `jq` for JSON validation in `scripts/validate.sh`

## Local development setup

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
cd zed-godot-enhanced

# Build the native host binary (for development)
cargo build

# Check the WASM build (Zed compiles its own copy on install)
cargo build --release --target wasm32-wasip1

# Run tests
cargo test
```

## Installing the extension in Zed (dev mode)

Open Zed, then go to **Extensions → Install Dev Extension…** and select this repository directory. Zed compiles the extension and loads it from the source tree. After a change, click **Rebuild** next to the extension on the Extensions page; **zed: open log** shows compiler errors.

Zed keeps installed extensions in its data directory: `~/Library/Application Support/Zed/extensions/` on macOS, `~/.local/share/zed/extensions/` on Linux and `%LOCALAPPDATA%\Zed\extensions\` on Windows. Prefer the "Install Dev Extension" UI over manual symlinks; the path may change between Zed versions.

## Validation

```bash
# Run all local checks (file structure, JSON, tests, WASM build)
bash scripts/validate.sh
```

The CI workflow (`.github/workflows/ci.yml`) runs the same checks on every push and pull request.

## Submitting changes

1. Fork the repository and create a branch from `master`.
2. Make your changes and run `cargo fmt`, `cargo clippy`, `cargo test`, and `scripts/validate.sh` locally.
3. Open a pull request. The CI will verify build and tests automatically.

## Project structure

```
extension.toml              — Zed extension manifest
Cargo.toml / src/gdscript.rs — Rust extension code
languages/
  gdscript/                 — GDScript tree-sitter queries and config
  gdshader/                 — GDShader tree-sitter queries and config
  godot_resource/           — Godot Resource (.tres/.tscn) config
debug_adapter_schemas/      — DAP schema for Godot debugger
scripts/validate.sh         — Local validation script
scripts/smoke_test_lsp.sh   — LSP TCP handshake test (--mock without Godot)
scripts/e2e_setup.sh        — Fixture copy + headless Godot + Zed window for a live check
tests/fixtures/             — Test input files and a Godot project
docs/, site/                — Project site (GitHub Pages)
.github/workflows/ci.yml    — CI definition
```
