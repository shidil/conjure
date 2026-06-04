# Changelog

All notable changes to **prompt-launcher** are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/);
this project aims for [Semantic Versioning](https://semver.org/).

## [1.0.0] — 2026-06-04

First shipped release. A Spotlight-style prompt-library launcher for macOS:
press a global hotkey, fuzzy-search your markdown prompt library, and the
selected prompt is pasted at the cursor in whatever app was focused.

Verified end-to-end on macOS dev-box hardware: `cargo tauri build` succeeds,
paste works across apps, and the hotkey survives a reboot from `/Applications`
with Login Items autostart — the v1 ship gate.

### The wedge

You live in LLM CLIs (Claude Code, ChatGPT, Codex) and reach for the same ~50
prompts repeatedly. Instead of retyping them or hunting through a notes app:
hit **`Cmd+Shift+Space`**, type a few characters, press Enter — the prompt lands
at your cursor, in any app.

### Features

- **Global hotkey overlay** — `Cmd+Shift+Space` summons a frameless, transparent,
  always-on-top overlay centered on the active display. Runs as an `Accessory`
  (no Dock icon).
- **Markdown prompt library** — prompts live as `~/.prompts/**/*.md` with YAML
  frontmatter (`title`, `tags`, `last_used`, `kind`). Loaded and hot-reloaded
  via `notify`; subdirectories act as tag groups.
- **Fuzzy search** — `nucleo` (the Helix/Zed matcher) over title + tags + body,
  with title matches weighted highest and a recency blend from `last_used`.
- **Paste at cursor** — on selection: hide overlay → restore focus to the prior
  app → synthesize `Cmd+V` → restore the prior clipboard. Measured at **~97ms
  median** work window on dev-box hardware (gate: `<220ms`).
- **First-run onboarding** — detects a missing Accessibility (TCC) grant, shows
  a native prompt that both registers the app in System Settings and opens the
  pane, and blocks the hotkey until granted (synthetic Cmd+V is silently dropped
  without it). Seeds `~/.prompts/` with example prompts when empty.
- **Latency gate** — an ignored-by-default macOS timing test
  (`crates/macos-shim/tests/timing.rs`) asserts the paste work window stays under
  220ms; a CI workflow runs build/clippy/fmt/unit-tests on every push + PR, with
  an informational nightly timing job. See README → "Timing gate (Phase 7)".

### Architecture

A Cargo workspace of focused crates:

- `app-core` — pure shared types (`Prompt`, `Frontmatter`) plus the
  `PromptAction` trait and `Context` struct (the v2 dispatch seam). No platform
  dependencies.
- `macos-shim` — frontmost-app capture, focus return, and Cmd+V synthesis.
  macOS-only.
- `prompt-store` — `~/.prompts/` loader, frontmatter parser, hot-reload.
- `search` — `nucleo`-backed fuzzy matcher.
- `app-tauri` — the Tauri 2 binary; webview UI, the `PasteAction` impl, and the
  `kind`-based dispatch in `select_prompt`.

### Forward-compat seams (built, not just promised)

v1 deliberately keeps a small surface but bakes in the seams v2 needs, so v2 is
additive rather than a rewrite:

- **`PromptAction` trait + `Context` struct** — `select_prompt` dispatches
  `Box<dyn PromptAction>` keyed on the prompt's `kind` field. v2's Smithers-style
  agent actions slot in as a new `kind` + impl without touching `app-core` or the
  dispatch. Proven by `crates/app-core/tests/seam.rs` (Linux-runnable) and
  `app-tauri/examples/v2_seam_proof.rs` (dev-box) — both dispatch a stub
  `AgentAction` through the unchanged trait.
- **`Context` carries v2-reserved fields** — `focused_window_title` (per-app
  routing) and `selection_text` (`{{selection}}` variables), both `None` in v1.
- **`kind` frontmatter field** — defaults to `"paste"`, so existing prompt files
  need no migration when v2 kinds arrive.

### Known limitations (scoped to v1)

- **macOS only.** Linux (X11/Wayland) and Windows are deferred — the Wayland
  synthetic-paste story is genuinely hard (see the dossier).
- **Ad-hoc signed, not notarized.** Personal-use build; notarization is v1.x.
- **No variables, per-app routing, multi-step prompts, agent actions, or sync.**
  All v2 (the seams above exist so they don't require a v1 rewrite).
- **Hotkey, focus-settle delay, and storage path are hard-coded.** Configurable
  in v1.x.

### Install

See the README's "Install (macOS)" section. In short: `cargo tauri build` →
ad-hoc `codesign` (mandatory — Sonoma+ drops synthetic Cmd+V from unbundled
binaries) → copy to `/Applications` → grant Accessibility on first run → add to
Login Items.

### Provenance

Built across 8 phases (scaffolding → spike port → prompt store → fuzzy search →
webview UI → end-to-end paste → Accessibility onboarding → timing gate →
forward-compat seam), each gated by two-stage (spec + quality) review. Greenlit
from idea #007 on 2026-05-26; v1 shipped 2026-06-04.

[1.0.0]: https://github.com/sdlio/prompt-launcher/releases/tag/v1.0.0
