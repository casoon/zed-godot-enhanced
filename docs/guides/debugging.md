---
title: Debugging
description: Launch or attach to a Godot game from the Zed Debug UI with .zed/debug.json.
order: 1
---

The extension registers Godot's debug adapter with Zed. Godot listens for it on port `6006`
while the editor is open.

## Launch and attach

Create `.zed/debug.json` in the project root:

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

Press `F4` and pick a configuration. **Launch** starts the project's main scene; **attach**
connects to a game that is already running.

Launching the main scene is verified with Zed 1.31 and Godot 4.7. Breakpoints, stepping and
`scene: "current"` are tracked in
[issue #14](https://github.com/casoon/zed-godot-enhanced/issues/14).

## Project path

`project` is optional. Left out, it is the workspace root. A relative path resolves against the
workspace root, so a Godot project in a subfolder works with `"project": "game"`.

## Options

Zed completes these keys from the extension's schema:

| Key | Meaning |
| --- | --- |
| `scene` | Scene to launch, e.g. `res://main.tscn` |
| `host`, `port` | Debug adapter address, default `127.0.0.1:6006` |
| `platform`, `device` | Target platform and device |
| `timeout` | Connection timeout |
| `playArgs` | Extra command-line arguments for the game |
| `debug_collisions`, `debug_paths`, `debug_navigation`, `debug_avoidance` | Godot's debug drawing |
| `profiling` | Start with the profiler |
| `disable_vsync`, `fixed_fps`, `time_scale` | Frame timing |
| `additional_options` | Further Godot options |

Example:

```json
[
  {
    "adapter": "godot",
    "label": "Main scene, collisions visible",
    "request": "launch",
    "scene": "res://main.tscn",
    "debug_collisions": true,
    "playArgs": ["--verbose"]
  }
]
```

## From a task

A Zed task whose command is `godot` becomes a debug scenario through the task locator:
`--path` sets `project`, a `.tscn` or `.scn` argument sets `scene`, and the remaining arguments
go to `playArgs`.
