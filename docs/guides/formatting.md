---
title: Formatting
description: Format GDScript on save with an external formatter.
order: 3
---

Formatting is not part of the extension. Zed runs an external formatter that reads GDScript on
stdin and writes the result to stdout. Set it under `languages.GDScript.formatter.external` and
make sure the command is on `PATH`.

## GDScript Formatter

[GDScript Formatter](https://gdquest.com/library/gdscript_formatter/) by GDQuest is written in
Rust and uses the same Tree-sitter grammar as this extension. Download a binary from its
[releases](https://github.com/GDQuest/GDScript-formatter/releases) and name it
`gdscript-formatter`:

```json
{
  "languages": {
    "GDScript": {
      "formatter": { "external": { "command": "gdscript-formatter", "arguments": [] } }
    }
  }
}
```

Add `"--use-spaces"` to `arguments` if the project indents with spaces.

## gdformat

`gdformat` comes with [GDScript Toolkit](https://github.com/Scony/godot-gdscript-toolkit)
(Python, `pip install gdtoolkit`):

```json
{
  "languages": {
    "GDScript": {
      "formatter": { "external": { "command": "gdformat", "arguments": ["-"] } }
    }
  }
}
```

[gdck](https://github.com/eth0net/gdck) reimplements GDScript Toolkit in Rust (`gdck format`,
`gdck lint`).

## Format on save

Set `"format_on_save": "on"` under `languages.GDScript`.
