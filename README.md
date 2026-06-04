# prompt-launcher

**prompt-launcher** is a Spotlight-style prompt launcher for macOS.

Press `Cmd+Shift+Space`, fuzzy-search your markdown prompt library, press Enter,
and the selected prompt is pasted at your cursor in the app you were already
using. It is built for people who reuse prompts across LLM apps, editors,
terminals, chat tools, and browsers.

Version: **1.0.0**. See [CHANGELOG.md](CHANGELOG.md).

## Requirements

- macOS on Apple Silicon or Intel.
- Rust and Cargo, if building from source.
- Node.js/npm for the webview build step used by Tauri.
- macOS Accessibility permission for `prompt-launcher.app`.

Accessibility is required because macOS treats synthetic paste events as an
assistive action. Without that permission, the app can open but cannot paste into
other applications.

## Install From Source

This release is built locally and ad-hoc signed. It is not notarized yet, so
Gatekeeper may warn on first launch. If macOS blocks the app, right-click
`prompt-launcher.app` and choose Open.

```sh
# Install the Tauri CLI if you do not already have a compatible 2.11.x version.
cargo install tauri-cli --version '^2.11' --locked

# Build the macOS app bundle. The UI build runs automatically.
cd app-tauri
cargo tauri build

# Ad-hoc sign the bundle.
codesign --force --deep --sign - ../target/release/bundle/macos/prompt-launcher.app

# Install it.
cp -R ../target/release/bundle/macos/prompt-launcher.app /Applications/

# Launch once from /Applications.
open /Applications/prompt-launcher.app
```

The codesign step is mandatory for local builds. On recent macOS versions,
synthetic paste from an unsigned or unbundled binary can be silently dropped even
after Accessibility is granted. Signing the `.app` gives macOS a stable app
identity for the permission.

On first run, prompt-launcher asks for Accessibility permission and opens System
Settings. Grant the permission, then use `Cmd+Shift+Space` to open the launcher.

To start prompt-launcher automatically after login, add
`/Applications/prompt-launcher.app` in **System Settings -> General -> Login
Items**. The app runs without a Dock icon; use the hotkey to show it.

## Usage

1. Press `Cmd+Shift+Space`.
2. Type a few characters from a prompt title, tag, or body.
3. Use the arrow keys to choose a result.
4. Press Enter to paste it into the app that was focused before the overlay
   opened.
5. Press Escape to dismiss the overlay without pasting.

Prompts live in `~/.prompts/`. On first run, the app creates that directory and
adds a few example prompts if it is empty.

Add a prompt by creating a markdown file under `~/.prompts/`:

```md
---
title: Code review
tags:
  - engineering
  - review
---

Review this code for correctness, edge cases, and missing tests.
Prioritize concrete findings with file and line references.
```

The `title` field is required. `tags` are optional. prompt-launcher may update a
`last_used` field in the frontmatter after you paste a prompt so recently used
prompts rank better. It does not otherwise rewrite your prompt files.

## Limitations

- macOS only. Linux and Windows are not supported in v1.0.0.
- Not notarized yet. Expect the standard Gatekeeper warning for a local
  open-source build.
- The hotkey is fixed to `Cmd+Shift+Space`.
- The prompt folder is fixed to `~/.prompts/`.
- Prompts are plain markdown. Variables, per-app routing, sync, multi-step
  prompts, and workflow actions are not included yet.

## Performance

The paste path is designed to feel instant: open the launcher, select a prompt,
and the text appears in the previously focused app without a visible handoff.
The implementation keeps the overlay small, uses fast fuzzy matching, and
restores your clipboard after paste.

## Architecture

The repository is a Rust workspace with a small Tauri app and focused crates:

- `app-core` - shared prompt types and action interfaces.
- `macos-shim` - macOS focus capture, focus return, and paste synthesis.
- `prompt-store` - markdown prompt loading, frontmatter parsing, and hot reload.
- `search` - fuzzy matching over prompt title, tags, and body.
- `app-tauri` - the desktop app, webview UI, and command wiring.

Tauri 2 provides the macOS app shell. The overlay UI is vanilla TypeScript and
Vite. Search is powered by `nucleo`.

## Contributing

Run the standard checks before opening a change:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd ui && npm install && npm run build
```

For macOS behavior changes, also build and run the signed app bundle from
`/Applications`; bare `cargo run` is not a valid end-to-end test for paste
delivery.

Planning history lives in [docs/plans/v1.md](docs/plans/v1.md), and future ideas
live in [docs/ROADMAP.md](docs/ROADMAP.md). Those files are contributor context,
not required reading for installing or using the app.

For a high-level map of how the crates and the paste flow fit together, see
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
