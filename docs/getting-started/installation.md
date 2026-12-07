---
title: Installation
description: Install the extension in Zed as a dev extension. Zed compiles it for you.
order: 1
---

The extension is not in the Zed extension registry. You install it as a dev extension from a
local clone; Zed compiles it during installation, so there is no separate build step.

## Requirements

- Zed, current version
- Godot 3.x or 4.x
- Rust installed via [rustup](https://rustup.rs): Zed compiles the extension for the
  `wasm32-wasip2` target and adds that target through rustup on its own. With Rust from
  Homebrew or Nix you must provide the target yourself.
- `nc`, `ncat` or `socat` on `PATH`: Zed talks to language servers over stdio, Godot over TCP,
  and one of these tools bridges the two

macOS ships `nc`, so there is nothing to install. On Linux and Windows, install a bridge:

```bash
# Ubuntu/Debian
sudo apt install netcat-openbsd

# Fedora
sudo dnf install nmap-ncat
```

On Windows, install Nmap and make sure `ncat` is on `PATH`.

## Install in Zed

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
```

Open **Extensions → Install Dev Extension…** and select the cloned folder. Zed compiles the
extension, builds the grammars and loads it. If something fails, **zed: open log** shows the
compiler output.

To update, run `git pull` in the folder and click **Rebuild** next to the extension on the
Extensions page.

Next: [connect Zed to Godot](../configuration/).
