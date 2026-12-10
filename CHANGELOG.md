# Changelog

All notable changes to the Zed Godot Enhanced extension will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Pages:** the footer links the matching CASOON service page.
- **Docs:** installation is clone plus **Install Dev Extension**, with Rust via rustup; the
  manual `cargo build` step is gone because Zed compiles the extension itself. Details:
  [Installation](https://casoon.github.io/zed-godot-enhanced/docs/getting-started/installation/).
- **Docs:** opening files in Zed from Godot lists the Zed path for Windows next to macOS and
  Linux. Details:
  [Configuration](https://casoon.github.io/zed-godot-enhanced/docs/getting-started/configuration/#open-files-in-zed-from-godot).
- **Docs:** the start page shows a gameplay script, its outline and a scene debug configuration;
  its code blocks use separate colours for keywords, types, constants and strings, and the
  outlines list one highlighted entry per line, as Zed shows them.
- **Docs:** the project site uses the current shared theme (0.27.0): coloured code on every
  page and code formatting in the comparison table.
- **Contributors:** CI and `scripts/validate.sh` check the WASM build for `wasm32-wasip2`, the
  target Zed compiles extensions for.

## [1.2.0] - 2026-12-06

### Added

- **Docs:** project site with installation, configuration, debugging and formatting guides at
  [casoon.github.io/zed-godot-enhanced](https://casoon.github.io/zed-godot-enhanced/).
- **GDShader:** the outline lists `uniform` declarations next to functions.
- **GDShader:** the outline also lists top-level `const` and `struct` declarations.
- **GDShader:** completion and outline labels are highlighted like shader code; `tags.scm`
  lists structs, functions and calls for symbol search.
- **GDScript:** ▶ on `func test_*` runs that test with GUT (task "Godot: run GUT test").
- **Godot Resource:** bracket matching, indentation and text objects for `.tscn`/`.tres` files.
- **GDShader:** `.gdshader` files get diagnostics, completion and hover from
  [gdshader-lsp](https://github.com/Dead-Shrimp-Studio/gdshader-lsp-cpp) when it is on `PATH`
  or set in `lsp.gdshader.binary.path`. Details:
  [Shaders](https://casoon.github.io/zed-godot-enhanced/docs/guides/shaders/).
- **LSP:** opt-in headless mode (`lsp.gdscript.settings.headless`) starts Godot as a windowless
  language server, so no Godot editor has to be open (macOS and Linux).
- **Tasks:** ▶ run indicators on `.tscn` headers and script `extends` lines with the tasks
  "Godot: run scene" and "Godot: run project".
- **Tasks:** "Godot: check script" (`--check-only`) and "Godot: open project in editor".

### Changed

- **Debugger:** the schema explains that `scene: "current"` is the scene open in the Godot editor.
- **Editor:** quotes auto-close only outside comments and strings, folded code shows ` ... `,
  and comments and strings get their own scopes for Zed's language overrides.
- **Docs:** the shader guide shows how to stop gdshader-lsp from writing `gdshader_lsp_log.txt`
  into the project (`--log-path none`).
- **Docs:** the README is a short overview that links to the project site; the site's guides
  cover headless mode, run buttons, `"playArgs": ["--headless"]` for debugging without a game
  window, and which debugger features were checked against Godot 4.7. The formatting guide
  recommends GDQuest's `gdscript-formatter`; engine docs open with `editor: go to declaration`.
- **Contributors:** `grammars/` from Zed's dev-extension build is ignored by git.
- **Contributors:** `scripts/e2e_setup.sh` and the App Quality Kit scenario
  `.aqk/scenarios/zed-e2e.yaml` prepare and describe a live check in Zed; the fixture project
  gained `player.gd`, `diagnostics_sample.gd`, `glow.gdshader` and `.zed/debug.json`.

### Removed

- **Docs:** `QUICKSTART.md`, `INSTALL_STEPS.md`, `MANUAL_INSTALL.md`, `TESTING_GUIDE.md`,
  `PROJECT_SUMMARY.md` and `TODO.md`; their current content is on the project site.
- **Contributors:** the scripts `install_to_zed.sh`, `verify_installation.sh`,
  `debug_zed_extension.sh`, `setup_godot_integration.sh` and `test_local.sh`, and the root
  `test.gd`; `scripts/e2e_setup.sh` replaces them.

## [1.1.0] - 2026-12-05

### Added

- **Debugger:** Zed Debug UI scenarios and a task locator (`[debug_locators.godot]`): launch with
  `scene`, `project` and `playArgs`, attach, and tasks that run `godot` become debug scenarios.
- **Debugger:** `project` defaults to the workspace root and resolves relative subfolders.
- **Debugger:** the schema covers Godot's launch flags (`scene`, `playArgs`, `timeout`,
  `debug_collisions`, `debug_paths`, `debug_navigation`, `debug_avoidance`, `profiling`,
  `disable_vsync`, `fixed_fps`, `time_scale`, `additional_options`).
- **GDScript:** completion and symbol labels are highlighted for functions, methods, classes,
  enums, constants, variables, properties, signals and keywords.
- **GDScript:** the outline lists `class_name`.
- **GDShader:** `.gdshaderinc` files are recognised.
- **Godot Resource:** the outline lists `[node]`, `[ext_resource]`, `[sub_resource]` and
  `[connection]` sections in `.tscn`, `.tres` and `.godot` files.
- **LSP:** `lsp.gdscript.settings` (`host`, `port`), workspace configuration and initialization
  options are passed to Godot; `socat` is used when `nc`/`ncat` is missing, with install hints
  per OS.
- **Contributors:** a Godot 4 fixture project, the LSP handshake smoke test
  `scripts/smoke_test_lsp.sh` (with `--mock` for CI), `.scm` syntax and manifest checks in
  `scripts/validate.sh`, and Rust unit tests for endpoints, paths, scenarios and labels.

### Changed

- **Languages:** GDScript and GDShader highlighting follows Godot 4 (built-ins, `self`/`super`,
  doc comments, `#region`, `when`, `breakpoint`, shader attributes and modifiers).

### Fixed

- **Extension:** `extension.toml` declares `[language_servers.gdscript]` and
  `[debug_adapters.godot]` again.
- **LSP:** `binary.path` and `binary.env` are respected.
- **LSP:** host and port are validated (IPv4 or `localhost`, port `1..=65535`) for LSP and DAP.
- **Contributors:** author metadata in `Cargo.toml` and hardcoded local paths in scripts.

## [1.0.0] - 2025-10-08

### Added

- **Extension:** first release, based on GDQuest's zed-gdscript 0.5.0: GDScript language server,
  Godot debug adapter and `gdformat` formatting.
- **Languages:** syntax highlighting, indents, outlines, brackets and injections for GDScript,
  GDShader and Godot resources, with Tree-sitter grammars by Preston Knopp (GDScript, Godot
  Resource) and GodOfAvacyn (GDShader).
- **Contributors:** validation script, GDScript test fixtures, README, CHANGELOG and MIT license.
