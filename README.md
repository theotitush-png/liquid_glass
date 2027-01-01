# ROB RUN — Liquid Glass Companion

A standalone Rust desktop companion UI with a translucent dark theme and a global **K** hotkey to show or hide the window.

## Features

- Liquid-glass-inspired panels and rounded UI
- Global K hotkey (when supported by the operating system)
- Accent color and opacity controls
- Settings saved locally
- Compact-layout and clock preference toggles

## Safety and compatibility

This is a standalone companion window. It does **not** inject into ROB RUN, inspect game memory, draw ESP over players, automate gameplay, or interact with Easy Anti-Cheat. It is designed to remain separate from the game.

## Build

Install the stable Rust toolchain, then run:

```bash
cargo run --release
```

On Linux, global hotkey support may require the desktop environment's keyboard/input permissions. If the K hotkey cannot be registered, the app reports the error in the window.

## Controls

- **K** — show/hide the companion window (when global hotkey registration succeeds)
