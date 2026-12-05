# Changelog

All notable changes to the Zed Godot Enhanced extension will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Docs:** project site with installation, configuration, debugging and formatting guides at
  [casoon.github.io/zed-godot-enhanced](https://casoon.github.io/zed-godot-enhanced/).
- **GDShader:** the outline lists `uniform` declarations next to functions.
- **GDShader:** the outline also lists top-level `const` and `struct` declarations.
- **Godot Resource:** bracket matching, indentation and text objects for `.tscn`/`.tres` files.
- **LSP:** opt-in headless mode (`lsp.gdscript.settings.headless`) starts Godot as a windowless
  language server, so no Godot editor has to be open (macOS and Linux).
- **Tasks:** ▶ run indicators on `.tscn` headers and script `extends` lines with the tasks
  "Godot: run scene" and "Godot: run project".

### Changed

- **Debugger:** the schema explains that `scene: "current"` is the scene open in the Godot editor.
- **Docs:** README explains `"playArgs": ["--headless"]` for debugging without a game window and
  that Godot's debug adapter sends no local variables.
- **Docs:** README recommends GDQuest's `gdscript-formatter` and explains opening engine docs
  with `editor: go to declaration`.
- **Contributors:** `grammars/` from Zed's dev-extension build is ignored by git.
- **Contributors:** `scripts/e2e_setup.sh` and the App Quality Kit scenario
  `.aqk/scenarios/zed-e2e.yaml` prepare and describe a live check in Zed; the fixture project
  gained `player.gd`, `diagnostics_sample.gd`, `glow.gdshader` and `.zed/debug.json`.

## [1.1.0] - 2026-12-05

### Added
- **Syntax-highlighted completion & symbol labels** (`label_for_completion`, `label_for_symbol`) for GDScript functions, methods, classes, enums, constants, variables, properties, signals, and keywords
- **Native Zed Debug UI & Task Locator integration** (`dap_config_to_scenario`, `dap_locator_create_scenario`, `[debug_locators.godot]`) supporting Launch (with scene/project/playArgs), Attach, and automatic Godot task detection
- **Zero-config & subfolder `project` path resolution** in `get_dap_binary` (auto-defaults to workspace root and resolves relative subfolders)
- **Godot Resource outline** (`languages/godot_resource/outline.scm`) for jumping to `[node]`, `[ext_resource]`, `[sub_resource]`, and `[connection]` sections in `.tscn`/`.tres`/`.godot` files
- **`class_name` support** in `languages/gdscript/outline.scm`
- **`.gdshaderinc` support** in `languages/gdshader/config.toml`
- **Ergonomic LSP configuration**: `lsp.gdscript.settings` (`host`, `port`), workspace configuration & initialization options forwarding, `socat` fallback when `nc`/`ncat` is missing, and OS-specific install hints
- **Expanded Godot DAP schema** (`debug_adapter_schemas/godot.json`): `scene`, `playArgs`, `timeout`, `debug_collisions`, `debug_paths`, `debug_navigation`, `debug_avoidance`, `profiling`, `disable_vsync`, `fixed_fps`, `time_scale`, `additional_options`
- **Minimal Godot 4 fixture project** (`tests/fixtures/godot_project/`) and **LSP TCP handshake smoke test** (`scripts/smoke_test_lsp.sh`, including `--mock` mode in CI)
- **Automated `.scm` Tree-sitter S-expression syntax validation** in `scripts/validate.sh`
- **24 automated Rust unit tests** covering LSP endpoint resolution, DAP connection validation, relative/absolute project path resolution, DAP scenario conversion, DAP task locator, and completion/symbol labels (including pre-parenthesized LSP labels)
- Manifest section regression checks in `scripts/validate.sh`

### Fixed
- Restored missing `[language_servers.gdscript]` and `[debug_adapters.godot]` declarations in `extension.toml`
- Respected `binary.path` and `binary.env` in `language_server_command`
- Added strict IPv4 (`localhost` supported) and port (`1..=65535`) validation for LSP and DAP
- Fixed author metadata in `Cargo.toml`
- Fixed platform extension paths and removed hardcoded local user paths in `scripts/test_local.sh`, `scripts/debug_zed_extension.sh`, and `scripts/setup_godot_integration.sh`

### Changed
- Synced `languages/gdscript/highlights.scm` and `languages/gdshader/highlights.scm` with modern Godot 4 / GDScript 2.0 & GDShader highlighting rules (global built-ins, `self`/`super`, `@comment.doc`, `#region`, `when`, `breakpoint`, `setget`, shader attributes & modifiers)

## [1.0.0] - 2025-10-08

### Added
- Initial release of Zed Godot Enhanced
- Complete GDScript Language Server integration
- Syntax highlighting for GDScript, GDShader, and Godot Resources
- Tree-sitter grammar integration with highlights, indents, outlines, brackets, injections
- Debug adapter support for Godot debugging
- Code formatting support via gdformat
- Comprehensive test suite with fixtures
- Validation script with 24 automated tests (100% pass rate)
- Complete documentation (README, TODO, PROJECT_SUMMARY)
- MIT License
- Based on GDQuest's zed-gdscript v0.5.0

### Enhanced Features (vs. GDQuest original)
- Validation script for measurable completeness
- Test fixtures for GDScript syntax validation
- Extended documentation with setup guides
- Project summary with metrics dashboard
- Detailed TODO with 8 phases and validation criteria
- Cargo.toml updated with proper metadata

### Technical
- Rust source code (src/gdscript.rs)
- Cargo build system
- Language configs for 3 file types (GDScript, GDShader, Godot Resource)
- Debug adapter schema (godot.json)
- Tree-sitter grammar files from trusted sources:
  - tree-sitter-gdscript (Preston Knopp)
  - tree-sitter-godot-resource (Preston Knopp)
  - tree-sitter-gdshader (GodOfAvacyn)

### Documentation
- README.md with complete feature list and setup instructions
- TODO.md with 100% measurable validation criteria
- PROJECT_SUMMARY.md for quick reference
- CHANGELOG.md (this file)
- LICENSE (MIT)

## [Unreleased]

### Planned
- CI/CD integration via GitHub Actions
- Additional test coverage
- Performance benchmarks
- Advanced validation scripts
- Community contributions guidelines
