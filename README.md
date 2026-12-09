# zed-godot-enhanced

Godot support for the [Zed](https://zed.dev) editor: the GDScript language server and debug
adapter built into Godot, run buttons for scenes, a GDShader language server, and syntax
highlighting with outlines for GDScript, GDShader and Godot resource files. It builds on
[GDQuest's zed-gdscript](https://github.com/GDQuest/zed-gdscript).

[![Version](https://img.shields.io/badge/version-1.2.0-blue.svg)](CHANGELOG.md)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

**Documentation:** [casoon.github.io/zed-godot-enhanced](https://casoon.github.io/zed-godot-enhanced/)

## What it does

- **Language server:** completion, hover and go to definition from Godot's GDScript language
  server, through `nc`, `ncat` or `socat`. Completion and symbol labels are highlighted. In
  headless mode the extension starts Godot itself, without an editor window.
- **Debugging:** launch or attach from the Zed Debug UI, with breakpoints, stepping and the
  call stack. Godot's run flags are in the schema, and tasks that run `godot` become debug
  scenarios.
- **Run buttons:** ▶ on `.tscn` headers and script `extends` lines runs the scene or the project.
- **Shaders:** diagnostics, completion and hover for `.gdshader` files through
  [gdshader-lsp](https://github.com/Dead-Shrimp-Studio/gdshader-lsp-cpp), which you install once.
- **Highlighting and outlines:** GDScript (`.gd`), GDShader (`.gdshader`, `.gdshaderinc`) and
  Godot resources (`.tscn`, `.tres`, `.godot`, `.import`, `.gdextension`). Outlines list
  `class_name`, shader uniforms and scene sections such as nodes and signal connections.

## Compared with zed-gdscript

| Feature | zed-godot-enhanced | GDQuest/zed-gdscript |
| --- | --- | --- |
| Highlighted completion and symbol labels | Yes | No |
| Zed Debug UI scenarios and task locator | Yes | No |
| `project` resolved from the workspace or a subfolder | Yes | No |
| Headless language server (no Godot window) | Yes | No |
| Run buttons for scenes and the project | Yes | No |
| GDShader language server (gdshader-lsp) | Yes | No |
| Outline for `.tscn`, `.tres`, `.godot` | Yes | No |
| `class_name` and shader `uniform` in the outline | Yes | No |
| `lsp.gdscript.settings` for host and port, `socat` fallback | Yes | No |
| In the Zed extension registry | No | Yes |

## Install

The extension is not in the Zed extension registry. Install it as a dev extension; Zed
compiles it during installation, which needs Rust installed via [rustup](https://rustup.rs).

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
```

In Zed, open **Extensions → Install Dev Extension…** and select the folder. Then turn on the
language server in Godot (**Editor Settings → Network → Language Server**) and open the project
in Zed.

## Guides

- [Installation](https://casoon.github.io/zed-godot-enhanced/docs/getting-started/installation/):
  requirements and the `nc`/`ncat`/`socat` bridge
- [Configuration](https://casoon.github.io/zed-godot-enhanced/docs/getting-started/configuration/):
  host and port, headless mode, engine documentation, opening files from Godot
- [Running scenes](https://casoon.github.io/zed-godot-enhanced/docs/guides/running/)
- [Shaders](https://casoon.github.io/zed-godot-enhanced/docs/guides/shaders/): installing
  gdshader-lsp
- [Debugging](https://casoon.github.io/zed-godot-enhanced/docs/guides/debugging/)
- [Formatting](https://casoon.github.io/zed-godot-enhanced/docs/guides/formatting/)

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). Before a pull request:

```bash
cargo fmt --check && cargo clippy -- -D warnings && cargo test
bash scripts/validate.sh
```

## Credits

Based on [GDQuest's zed-gdscript](https://github.com/GDQuest/zed-gdscript) by Mark Brand,
Richard Taylor, Radu Gafita, Nathan Lovato and Artemy Fedotov. Extended by Jörn Seidel.

## License

MIT, see [LICENSE](LICENSE).
