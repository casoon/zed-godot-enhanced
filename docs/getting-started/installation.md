---
title: Installation
description: Build the extension for wasm32-wasip1 and install it in Zed as a dev extension.
order: 1
---

The extension is not in the Zed extension registry yet. You build it once and install it as a
dev extension.

## Requirements

- Zed, current version
- Godot 3.x or 4.x
- `nc`, `ncat` or `socat` on `PATH`: Zed talks to language servers over stdio, Godot over TCP,
  and one of these tools bridges the two
- Rust with the `wasm32-wasip1` target

Install a bridge:

```bash
# macOS
brew install netcat

# Ubuntu/Debian
sudo apt install netcat-openbsd

# Fedora
sudo dnf install nmap-ncat
```

On Windows, install Nmap and make sure `ncat` is on `PATH`.

## Build

```bash
git clone https://github.com/casoon/zed-godot-enhanced.git
cd zed-godot-enhanced

rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

## Install in Zed

Open **Extensions → Install Dev Extension…** and select the cloned folder. Zed builds the
grammars and loads the extension. Installed extensions live in:

- macOS: `~/Library/Application Support/Zed/extensions/installed/`
- Linux: `~/.config/zed/extensions/installed/`

Next: [connect Zed to Godot](../configuration/).
