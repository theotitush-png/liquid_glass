# ROB RUN — Liquid Glass Companion

A standalone Rust desktop companion UI with a translucent dark theme and a global **K** hotkey to show or hide the window.

## Download and launch on Windows

1. Open the repository's [Actions page](https://github.com/theotitush-png/liquid_glass/actions).
2. Select **Build Windows app**.
3. If no run has started yet, choose **Run workflow** and confirm on the `main` branch.
4. Open the completed workflow run and scroll to **Artifacts**.
5. Download `robrun-companion-windows` and extract the ZIP.
6. Double-click `robrun-companion.exe`.

Windows may show a SmartScreen warning because the executable is an unsigned build. Only run it if you trust the source and have reviewed the repository.

## Features

- Liquid-glass-inspired panels and rounded UI
- Global K hotkey (when supported by the operating system)
- Accent color and opacity controls
- Settings saved locally
- Compact-layout and clock preference toggles

## Safety and compatibility

This is a standalone companion window. It does **not** inject into ROB RUN, inspect game memory, draw ESP over players, automate gameplay, or interact with Easy Anti-Cheat. It is designed to remain separate from the game.

## Build locally

Install the stable Rust toolchain, then run:

```bash
cargo run --release
```

On Linux, global hotkey support may require the desktop environment's keyboard/input permissions. If the K hotkey cannot be registered, the app reports the error in the window.

## Controls

- **K** — show/hide the companion window (when global hotkey registration succeeds)
