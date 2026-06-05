# Architecture

A high-level map of how Conjure fits together, for anyone (human or
agent) making changes. It describes **what's true in the code today**, not the
build history (that's `docs/plans/v1.md`) or future ideas (`docs/ROADMAP.md`).

Keep this file simple. When you change a crate boundary, the dispatch flow, or
the macOS integration, update the relevant section here.

---

## What the app is

A macOS menu-less (Accessory) Tauri app. A global hotkey shows a borderless
overlay; you fuzzy-search markdown prompts and the selected one is pasted into
whatever app was focused before the overlay appeared.

```
  Cmd+Shift+Space
        │
        ▼
 ┌──────────────────┐   capture frontmost app (before show)
 │  app-tauri       │──────────────────────────────────────┐
 │  (hotkey handler)│                                       │
 └──────────────────┘                                       ▼
        │ show overlay                            ┌──────────────────┐
        ▼                                         │   macos-shim     │
 ┌──────────────────┐   search query (IPC)        │  focus capture   │
 │   webview UI     │────────────────────────────▶│  focus restore   │
 │   (ui/, TS)      │◀──── hits (IPC) ────────────│  Cmd+V synthesis │
 └──────────────────┘                             │  accessibility   │
        │ Enter → select_prompt(id) (IPC)         └──────────────────┘
        ▼                                                  ▲
 ┌──────────────────┐    list/touch    ┌──────────────┐    │ restore + paste
 │   app-tauri      │─────────────────▶│ prompt-store │    │
 │  select_prompt   │                  │ ~/.prompts/  │    │
 │  (dispatch)      │   query corpus   ├──────────────┤    │
 │                  │─────────────────▶│   search     │    │
 │                  │   PromptAction   │  (nucleo)    │    │
 │                  │──────────────────┴──────────────┴────┘
 └──────────────────┘   ::execute(&ctx)
```

The whole interaction is: **capture focus → show → search → select → restore
focus → paste → restore clipboard → bump recency.**

---

## Crates (Rust workspace)

Six members. Dependencies point downward; nothing below depends on `app-tauri`.

| Crate | Responsibility | Platform |
|-------|----------------|----------|
| `app-core` | Pure shared types (`Prompt`, `Frontmatter`) and the `PromptAction` trait + `Context` struct. No platform or I/O deps. | any |
| `config` | XDG-located TOML user config (`~/.config/conjure/config.toml`): hotkey, storage path, focus-settle. Serde-only; absent file or fields → v1 defaults. | any |
| `prompt-store` | Load `~/.prompts/**/*.md`, parse frontmatter, atomically rewrite `last_used`, and watch for changes. | any |
| `search` | In-memory fuzzy search over a `Vec<Prompt>` corpus. | any |
| `macos-shim` | Capture/restore frontmost app, synthesize Cmd+V, read/request Accessibility. **All macOS-gated**; compiles to an empty stub elsewhere. | macOS |
| `app-tauri` | The desktop binary. Hotkey handler, Tauri command surface, the concrete `PasteAction`, `kind`-based dispatch, tray icon, settings window, AX auto-poll. | macOS (GUI) |

`app-core` is the hinge: it has no dependencies of its own, so both the pure
crates (`prompt-store`, `search`) and the platform crate (`app-tauri` ←
`macos-shim`) can share its types without pulling in macOS frameworks.

---

## The core data types (`app-core`)

- **`Frontmatter`** — `title` (required), `tags`, `last_used` (app-managed), and
  `kind` (defaults to `"paste"`). `kind` is the dispatch key (see below).
- **`Prompt`** — a loaded file: a stable `id` (the path relative to
  `~/.prompts/` with `/` → `__`, e.g. `claude/review.md` → `claude__review.md`),
  the `PathBuf`, the `Frontmatter`, and the markdown `body`.
- **`Context<'a>`** — what an action receives: `prompt`, `focused_app_pid`, plus
  `focused_window_title` and `selection_text` (reserved, always `None` today).
- **`PromptAction`** — `fn execute(&self, ctx: &Context) -> Result<()>`. The
  action a prompt performs when selected.

## The dispatch seam (how a selection becomes an effect)

`app-tauri`'s `select_prompt` command does **not** hardcode a paste. It builds a
`Context` and picks an action by the prompt's `kind`:

```
kind == "paste"  → PasteAction          (the only impl today)
kind == other    → PasteAction + warn   (forward-compat fallback)
```

`PasteAction` lives in `app-tauri` (not `app-core`) because pasting is a macOS
effect (it calls `macos-shim`), and `app-core` must stay platform-free.

This is the extension point: a future action kind (e.g. running an agent
workflow) is a new `PromptAction` impl plus a new match arm — no change to
`app-core` or the command flow. `app-tauri/examples/v2_seam_proof.rs` and
`crates/app-core/tests/seam.rs` demonstrate exactly that.

---

## The paste flow (the load-bearing path)

When you press the hotkey and select a prompt:

1. **On hotkey press** (`app-tauri/src/lib.rs`): if Accessibility isn't granted,
   re-show onboarding and stop. Otherwise capture the frontmost app's pid
   **before** the overlay shows (once we show, *we* are frontmost), stash it, and
   show the overlay.
2. **On Enter** (`select_prompt` in `commands.rs`): hide the overlay (so focus
   has somewhere to return), take the stashed pid, build a `Context`, and run the
   selected `PromptAction`.
3. **`PasteAction::execute`** (`macos-shim`): restore focus to the captured pid,
   then paste — set the clipboard, wait a fixed focus-settle delay, synthesize
   Cmd+V, then restore the user's prior clipboard.
4. **After a successful paste**: `prompt-store.touch(id)` bumps `last_used` so the
   prompt ranks higher next time. (Skipped if the paste was skipped — e.g. focus
   didn't land — so recency reflects real use.)

### macOS facts that constrain this path

These are non-obvious and easy to regress. They live in detail in `AGENTS.md`
("Locked-in spike findings"); the essentials:

- **The app must be a signed `.app` bundle.** macOS silently drops synthetic
  Cmd+V from unsigned/unbundled binaries even with Accessibility granted. Ad-hoc
  signing is enough. `cargo run` is not a valid paste test.
- **Cmd+V is synthesized via a virtual keycode**, not a Unicode char (the Unicode
  path traps when Cmd is held).
- **There is a fixed focus-settle delay** before the synthetic paste; too short
  and the keystroke arrives before the target app reclaims key focus.
- **Accessibility has two checks**: a silent read (for re-checks) and a prompting
  variant that *also registers the app* in System Settings. Only the prompting
  one makes the app appear in the Accessibility list on a fresh install.

---

## Prompt store (`prompt-store`)

- **`list()`** walks `~/.prompts/` recursively, parses every `*.md` with leading
  `---` frontmatter, and skips (logs, doesn't fail on) malformed files — one bad
  file never breaks the launcher.
- **`touch(id)`** atomically rewrites a prompt's file with a fresh `last_used`
  (write to a hidden tmp sibling, then `rename`). It's the **only** time the app
  writes to a user's prompt files.
- **`watch()`** spawns a thread that emits a single debounced `Reloaded` event
  after filesystem activity settles. Crucially, it **suppresses the events caused
  by its own `touch()`** (via a short-TTL path registry), so bumping recency
  doesn't trigger a spurious reload.

## Search (`search`)

- A synchronous matcher (`nucleo-matcher`) over an in-memory corpus, rebuilt via
  `update()` on reload. Per-field haystacks are pre-computed.
- **Scoring**: title matches weigh 3×, tags 2×, body 1×; added to a **recency
  bonus** (14-day half-life exponential decay on `last_used`). Non-matches are
  dropped; ties break by recency then `id` for deterministic ordering.
- **Empty query** is special-cased: returns *all* prompts ordered by recency, so
  the overlay opens showing your most-recently-used prompts.

---

## Webview UI (`ui/`, vanilla TypeScript + Vite)

No framework — the overlay has a search input, a results list, and a count.
`ui/src/main.ts` is the whole interaction:

- Talks to Rust over Tauri IPC: `search`, `select_prompt`, `hide_overlay`
  (plus `request_accessibility` / `recheck_accessibility` from the onboarding
  window, `ui/src/onboarding.ts`).
- Debounces typing (~50ms) and **drops stale search responses** via an inflight
  token, so fast typing never renders an out-of-order result.
- Keyboard: `↑/↓` move, `Enter` selects, `Esc` dismisses, `Cmd+1..9` jump-select.
- Resets and pre-warms the recency-ordered list after each select/dismiss so the
  next hotkey show is instant.

All window operations (hide, focus) are routed through **Rust commands**, not
called directly from JS — Tauri 2 denies core window commands from the webview
without a capabilities set, so the Rust-command route is the deliberate pattern.

---

## Where things live (quick index)

| You want to change… | Look in |
|---------------------|---------|
| The hotkey, or what happens on press | `app-tauri/src/lib.rs` (parse + register from config; handler reads `AppState.shortcut` so live re-register fires) |
| The IPC command surface / dispatch | `app-tauri/src/commands.rs` |
| What a selected prompt *does* (new action kind) | `app-tauri/src/action.rs` + `crates/app-core/src/action.rs` |
| Focus capture / paste / Accessibility | `crates/macos-shim/src/` |
| Loading, parsing, or touching prompt files | `crates/prompt-store/src/` |
| Ranking / fuzzy matching | `crates/search/src/` |
| The overlay UI / keybindings | `ui/src/main.ts` |
| First-run example prompts | `app-tauri/src/bootstrap.rs` |
| Shared types (`Prompt`, `Context`, traits) | `crates/app-core/src/` |
| User config schema, file location, load/save | `crates/config/src/lib.rs` (`~/.config/conjure/config.toml`) |
| Menu-bar tray menu items + actions | `app-tauri/src/tray.rs` + the tray builder in `app-tauri/src/lib.rs` |
| Accessibility-grant auto-poll | `app-tauri/src/ax_poll.rs` |
| Settings window UI / form | `ui/settings.html` + `ui/src/settings.ts`; commands in `app-tauri/src/commands.rs` (`get_config`, `set_config`) |

## Conventions

- **macOS-only v1.** Don't add cross-platform abstractions speculatively; keep
  platform code behind `#[cfg(target_os = "macos")]` with a non-macOS stub so the
  pure crates still build anywhere.
- **`app-core` stays pure.** No I/O, no platform deps. If a type needs an effect,
  the effect lives in `app-tauri` (or a platform crate), not `app-core`.
- **The dispatch trait is the extension seam.** New behavior is a new
  `PromptAction` + a `kind` arm, not a special case bolted into `select_prompt`.
- See `AGENTS.md` for the full house rules and the macOS gotchas you must not
  re-discover.
