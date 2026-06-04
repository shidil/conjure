# prompt-launcher

Spotlight-style prompt-library launcher for macOS. Global hotkey → fuzzy-search prompts → paste at cursor.

**Status:** Phase 8 in progress (polish + signed `.app`). The v2 forward-compat seam is now built and proven: a `PromptAction` trait + `Context` struct in `app-core`, a concrete `PasteAction` in `app-tauri`, and `select_prompt` dispatching by the prompt's `kind` field — so v2's Smithers-style agent actions slot in without a v1 rewrite (see [`crates/app-core/tests/seam.rs`](crates/app-core/tests/seam.rs) and [`app-tauri/examples/v2_seam_proof.rs`](app-tauri/examples/v2_seam_proof.rs)). Phase 7's `<220ms` latency gate is verified on dev-box hardware (median 97.5ms). Remaining: build + ad-hoc-sign the `.app`, install to `/Applications`, reboot-test the hotkey. Plan: [`docs/plans/v1.md`](docs/plans/v1.md). Greenlit 2026-05-26.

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

- `app-core` — shared types (`Prompt`, `Frontmatter`) + the `PromptAction` trait and `Context` struct (the v2 dispatch seam). Pure; no platform deps.
- `macos-shim` — frontmost-app capture, focus return, paste synthesis. macOS-only.
- `prompt-store` — `~/.prompts/` loader, frontmatter parser, hot-reload via `notify`.
- `search` — `nucleo`-backed fuzzy matcher over prompts.
- `app-tauri` — the Tauri binary; wires everything together + webview UI. Hosts `PasteAction` (the macOS-effectful `PromptAction` impl) and the `kind`-based dispatch in `select_prompt`.

## Phases

1. ✅ Tauri scaffold + spike port (`macos-shim`). (commits cc67941, b3720f6, 449bc84, 3951965)
2. ✅ `~/.prompts/` loader with hot-reload. (commits d3475b6, 48368f7, 1c088cf, 0bee3ee)
3. ✅ `nucleo-matcher` search + CLI smoke binary. (commits 0f70d7d, abf8bc1, b22ccfd)
4. ✅ Webview UI (vanilla TS + Vite, three Tauri commands).
5. ✅ End-to-end paste flow (capture → hide → restore → paste → touch). (commits 3f61332, 8487166) Smoke-verified across Terminal/TextEdit/browser.
6. ✅ Accessibility onboarding + first-run `~/.prompts/` bootstrap. (commits 96c2447, 9fb2a87, 6926128 + fixes c0715b8, f184713, 9b3bb38, 3a818e4) Fresh-install simulation verified: revoked grant → onboarding window → native permission prompt (registers app + opens Settings, self-dismissing) → grant → 3 example prompts bootstrapped; already-granted relaunch skips onboarding; non-empty relaunch doesn't clobber.
7. ✅ Timing harness + `<220ms` latency gate. macOS-only ignored-by-default timing test (`crates/macos-shim/tests/timing.rs`) + CI workflow + dev-box runbook (see ["Timing gate (Phase 7)"](#timing-gate-phase-7)).
8. ⏳ Polish + signed `.app`. **In progress.** v2 forward-compat seam built + proven (`PromptAction` trait + `Context` in `app-core`, `PasteAction` + `kind`-dispatch in `app-tauri`, seam proof in `crates/app-core/tests/seam.rs` + `app-tauri/examples/v2_seam_proof.rs`). Remaining: build/sign the `.app`, install to `/Applications`, reboot-test.

See [`docs/plans/v1.md`](docs/plans/v1.md) for the full plan including exact file paths, code skeletons, verification gates, and forward-compat seams for v2 (Smithers-style agent actions, Linux/Wayland).

## Resuming on a new machine

If you've just cloned this repo and want to continue the build:

1. Install Rust 1.88 (the `rust-toolchain.toml` will auto-select it if rustup is installed).
2. `cargo build --workspace` — verifies the committed `Cargo.lock` resolves cleanly.
3. `cargo test --workspace` — the non-GUI crates pass (7 app-core [2 prompt + 3 action + 2 seam] + 7 prompt-store + 11 search + 1 macos-shim smoke + 5 app-tauri commands). On macOS the full GUI build runs too; on Linux `app-tauri` needs GTK/WebKit system libs to build (`cargo test -p app-core -p prompt-store -p search -p macos-shim` runs the platform-independent set).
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

## Install (macOS)

v1 is a personal-use, ad-hoc-signed build — no notarized release yet (that's v1.x, when the app goes to anyone other than its author).

```sh
# 1. Build the bundle (the UI is built automatically via beforeBuildCommand).
cd app-tauri
cargo tauri build

# 2. Ad-hoc codesign. macOS Sonoma+ gates synthetic Cmd+V *delivery* on the
#    caller being a bundled, signed app — TCC keys on the bundle identifier,
#    not the binary path. Ad-hoc (`-`) signing satisfies this; a bare
#    `cargo run` binary will silently drop every paste even with Accessibility
#    granted. This step is NOT optional.
codesign --force --deep --sign - ../target/release/bundle/macos/prompt-launcher.app

# 3. Install.
cp -R ../target/release/bundle/macos/prompt-launcher.app /Applications/

# 4. Launch once from /Applications so first-run onboarding fires:
open /Applications/prompt-launcher.app
```

**First run:** the onboarding window walks you through granting Accessibility
(**System Settings ▸ Privacy & Security ▸ Accessibility**) — the native prompt
both registers the app in that list and opens the pane. Once granted, the hotkey
works immediately; the app also seeds `~/.prompts/` with a few example prompts if
the directory is empty.

**Autostart (optional):** **System Settings ▸ General ▸ Login Items ▸ +** →
`prompt-launcher.app`. The app runs as an `Accessory` (no Dock icon); summon it
with **`Cmd+Shift+Space`**.

**Ship gate (v1 done):** bundle in `/Applications`, autostarts, and the hotkey
still works after a reboot.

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
