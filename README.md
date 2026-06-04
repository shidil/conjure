# prompt-launcher

Spotlight-style prompt-library launcher for macOS. Global hotkey → fuzzy-search prompts → paste at cursor.

**Status:** Phase 7 complete (timing harness + `<220ms` latency gate — a macOS-only, ignored-by-default CGEvent-style timing test measures the paste *work window* (clipboard set + Cmd+V synthesis, excluding the intentional focus-settle/restore sleeps) and asserts it stays under 220ms; CI runs build/clippy/fmt/unit-tests on every push + PR, with an informational nightly timing job). Phase 8 (polish + signed `.app`) is next. Plan: [`docs/plans/v1.md`](docs/plans/v1.md). Greenlit 2026-05-26.

## Wedge

You use LLM CLIs (Claude Code, ChatGPT, Codex) all day. You have ~50 prompts you reach for repeatedly. Right now you retype them or hunt through a notes app. This app: hit `Cmd+Shift+Space`, type 3 chars, hit Enter, the prompt is at your cursor — anywhere, any app.

## Architecture

```
+--------------------+   global       +-------------------+   paste    +----------+
| previously-focused | <--hotkey----- |  Tauri overlay    | --Cmd+V--> | original |
| app (Claude, etc.) |                |  (webview UI)     |            | (paste)  |
+--------------------+                +-------------------+            +----------+
                                              |
                                              v
                                      +----------------+
                                      | ~/.prompts/*.md|
                                      | (nucleo search)|
                                      +----------------+
```

## Crates

- `app-core` — shared types, `PromptAction` trait, `Context` struct.
- `macos-shim` — frontmost-app capture, focus return, paste synthesis. macOS-only.
- `prompt-store` — `~/.prompts/` loader, frontmatter parser, hot-reload via `notify`.
- `search` — `nucleo`-backed fuzzy matcher over prompts.
- `app-tauri` — the Tauri binary; wires everything together + webview UI.

## Phases

1. ✅ Tauri scaffold + spike port (`macos-shim`). (commits cc67941, b3720f6, 449bc84, 3951965)
2. ✅ `~/.prompts/` loader with hot-reload. (commits d3475b6, 48368f7, 1c088cf, 0bee3ee)
3. ✅ `nucleo-matcher` search + CLI smoke binary. (commits 0f70d7d, abf8bc1, b22ccfd)
4. ✅ Webview UI (vanilla TS + Vite, three Tauri commands).
5. ✅ End-to-end paste flow (capture → hide → restore → paste → touch). (commits 3f61332, 8487166) Smoke-verified across Terminal/TextEdit/browser.
6. ✅ Accessibility onboarding + first-run `~/.prompts/` bootstrap. (commits 96c2447, 9fb2a87, 6926128 + fixes c0715b8, f184713, 9b3bb38, 3a818e4) Fresh-install simulation verified: revoked grant → onboarding window → native permission prompt (registers app + opens Settings, self-dismissing) → grant → 3 example prompts bootstrapped; already-granted relaunch skips onboarding; non-empty relaunch doesn't clobber.
7. ✅ Timing harness + `<220ms` latency gate. macOS-only ignored-by-default timing test (`crates/macos-shim/tests/timing.rs`) + CI workflow + dev-box runbook (see ["Timing gate (Phase 7)"](#timing-gate-phase-7)).
8. ⏳ Polish + signed `.app`. **Next.**

See [`docs/plans/v1.md`](docs/plans/v1.md) for the full plan including exact file paths, code skeletons, verification gates, and forward-compat seams for v2 (Smithers-style agent actions, Linux/Wayland).

## Resuming on a new machine

If you've just cloned this repo and want to continue the build:

1. Install Rust 1.88 (the `rust-toolchain.toml` will auto-select it if rustup is installed).
2. `cargo build --workspace` — verifies the committed `Cargo.lock` resolves cleanly.
3. `cargo test --workspace` — 26 / 26 passing (2 app-core + 7 prompt-store + 4 search-unit + 7 search-integration + 1 macos-shim smoke + 5 app-tauri commands).
4. For the webview: `cd ui && npm install && npm run build`. The dist/ output is what `tauri.conf.json` ships as `frontendDist`.
5. For a runnable bundle: `cd app-tauri && cargo tauri build && codesign --force --deep --sign - ../target/release/bundle/macos/prompt-launcher.app`. Bare `cargo run` is not supported (synthetic Cmd+V silently fails from unbundled binaries on Sonoma+).
6. Read [`AGENTS.md`](AGENTS.md) for house rules + the locked-in spike findings (mandatory).
7. Read [`docs/plans/v1.md`](docs/plans/v1.md). Find the first `⏳` phase. Pick up there.

If you're using an AI coding assistant (Claude Code, Codex, etc.) to drive the build, paste `AGENTS.md` + the relevant phase section from `docs/plans/v1.md` into the assistant's context. The plan was written for agent-driven execution.

## Timing gate (Phase 7)

The paste loop has a perceived-latency budget. The spike baseline was **~170ms**
hotkey→paste (5 cycles, 164–177ms); the gate is **`< 220ms`** (20ms slack).

**Verified on macOS dev-box hardware (2026-06-04):** median work window **97.5ms**,
max 151ms (cycle 0 cold-start; cycles 1–4 settled at ~97ms) — comfortably under
the 220ms gate. The median-over-max assertion is what lets the cold first cycle
not red the gate; steady-state per-paste work is ~97ms, below the spike's 170ms
average (which folded the warmup cycle into its mean).

The gate measures the **work window only** — clipboard set + Enigo construction +
synthetic Cmd+V — and deliberately **excludes** the two intentional sleeps inside
`paste_text`: the 150ms `FOCUS_SETTLE` and the 200ms `CLIPBOARD_RESTORE_DELAY`
(350ms of deliberate sleeping). A naive wall-clock around `paste_text` would read
~520ms and the gate would be meaningless, so `crates/macos-shim/tests/timing.rs`
drives the contiguous work unit (`time_paste_work`) and times just that window,
asserting the **median** of 5 cycles is under 220ms.

### Run it on a macOS dev box (authoritative)

```sh
cargo test -p macos-shim --test timing -- --ignored --nocapture
```

The test is `#[ignore]`d, so a plain `cargo test` skips it — you must pass
`--ignored` to run it. `--nocapture` prints each cycle's measured window plus the
median/max.

**Prerequisite:** Accessibility permission must be granted to the running binary
or terminal. Synthetic Cmd+V is TCC-gated and is silently dropped without the
grant (see the Accessibility note in [`AGENTS.md`](AGENTS.md) locked-in findings;
on Sonoma+ the events also require a bundled `.app` for the real end-to-end flow).
The test also needs a real, interactive (logged-in GUI) window-server session.

### CI

`.github/workflows/ci.yml` runs `build-and-lint` (build + clippy `-D warnings` +
`cargo fmt --check` + `cargo test --workspace`) on every push to `main` and every
PR; the `#[ignore]`d timing test is skipped there automatically. A separate
`timing` job runs on manual dispatch + a nightly cron, but it is
**informational-only** and `continue-on-error: true`: GitHub's headless
`macos-latest` runners have no interactive window-server session and no TCC grant,
so synthetic Cmd+V cannot be delivered — a red there says nothing about real
latency. **The manual dev-box run above is the authoritative gate.**

## Why these choices

- **Tauri 2** validated by spike (`~/spikes/prompt-launcher-core/001-hotkey-paste-loop/`) — ~170ms hotkey→paste, all sub-questions VALIDATED on macOS Sonoma+.
- **macOS-only v1** — spike confirmed macOS; Linux/Wayland deferred (Wayland synthetic-paste story is genuinely hard; see dossier § 8).
- **No UI framework** — webview has ~3 interactive elements; vanilla TS keeps cold-start lean.
- **`nucleo` over `fzf-rs`** — dossier's choice; Helix/Zed-quality matcher with no foreign-process dependency.
- **Mandatory `.app` bundling** — load-bearing spike finding; macOS Sonoma+ silently drops synthetic Cmd+V from bare binaries even with Accessibility granted.

## v2 directions (deferred, seams baked in)

- Kicking off agent workflows (e.g. Smithers) — `PromptAction` trait with `kind: paste | agent` field in frontmatter; v1 ships `PasteAction`, v2 adds `AgentAction`.
- Linux X11 + Wayland.
- Variables (`{{filename}}`, `{{selection}}`).
- Per-app routing.
