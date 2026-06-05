# Roadmap

> Status of v1: ✅ **shipped as v1.0.0** (2026-06-04). See [`CHANGELOG.md`](../CHANGELOG.md).
>
> This file parks post-v1 ideas so they aren't lost. Nothing here is committed or
> scheduled. Per the plan's own guidance (`docs/plans/v1.md` §"Phase 8"),
> **dogfood v1 for a week before starting any v1.x work** — let real annoyances,
> not speculation, drive the cut.

Items are sourced from the v1 plan's deferrals (`docs/plans/v1.md`), the dossier
(`~/.hermes/ideas/research/007-prompt-library-launcher.md`), `AGENTS.md`'s
out-of-scope list, `docs/DESIGN.md`, and findings from the build itself. Each
links back to where it was deferred.

---

## v1.1 — shipped ✅

Per the v1.1 plan (`docs/plans/v1.1.md`), the dogfood-week polish landed as a
single coherent cut. See [`CHANGELOG.md`](../CHANGELOG.md) for the changelog
entry; the items below moved from "parked" to "shipped":

- **Configurable hotkey** — `[hotkey] modifiers/key` in
  `~/.config/conjure/config.toml`. Unknown tokens fall back to v1's
  `Cmd+Shift+Space` so a typo can't brick the launcher. Re-registered live
  from the settings window.
- **Configurable storage path** — `[storage] prompts_path` with leading-`~/`
  expansion. Applies on next launch (FsPromptStore is built once).
- **Configurable focus-settle delay** — hidden under "Advanced" in settings
  (`[advanced] focus_settle_ms`); the timing harness still gates against the
  150ms default so config can't soften the latency contract.
- **Tray icon** — menu-bar item with Settings / Open library folder / Quit.
- **Accessibility-grant auto-poll** — 1Hz background poll auto-dismisses the
  onboarding window the moment the grant lands; the manual "I've enabled it"
  button is kept as a fallback.
- **Settings window** — webview with hotkey checkboxes, library path, and an
  Advanced disclosure for focus-settle. Opened from the tray.

### Still parked for v1.2

- **Clipboard-manager opt-out** — detect Maccy / Paste / Alfred and skip the
  clipboard stash when present, so prompts don't pollute clipboard history. Real
  daily annoyance for anyone running a clipboard manager; self-contained.
  (dossier §224)
- **Light theme** — token overrides already scoped in `docs/DESIGN.md` §343
  ("deferred — v1.x"). Mechanical once wanted.

### Distribution
- **Real Developer ID signing + notarization** — required the moment the app goes
  to anyone but its author. Ad-hoc signing satisfies TCC for personal use;
  notarization is the gate for *sharing*. Highest-leverage item if distribution
  ever matters. (`docs/plans/v1.md` §993)

### Engineering hygiene
- **Structured logging** — swap the `eprintln!("phase-N: …")` calls for a real
  `tracing` setup. Pure polish; do it when the phase-tagged logs feel noisy.
  (`docs/agent-prompts/phase-5-claude-code.md` §219)

---

## v2 — new capabilities (architecture already seam-proven where noted)

Out of scope for v1.x. Listed so the v1.1 cut stays disciplined and these don't
creep in.

- **Agent actions (`kind: agent`)** — fire an agent workflow (Smithers-style)
  instead of pasting text. **The forward-compat seam for this is already built and
  proven** (`PromptAction` trait + `Context` + `kind`-dispatch; see
  `crates/app-core/tests/seam.rs` and `app-tauri/examples/v2_seam_proof.rs`), so it's
  additive, not a rewrite. Tracked as **ideas-board idea #018**.
- **Variables** — `{{filename}}`, `{{selection}}`, `{{datetime}}`. Reads from
  `Context.selection_text` (already reserved, currently `None`). (dossier §126)
- **Per-app routing** — auto-surface the right prompts when a given app is focused.
  Reads from `Context.focused_window_title` (already reserved, currently `None`).
- **Multi-step prompts / pipelines** — chained prompts.
- **Linux (X11 + Wayland)** — the Wayland synthetic-paste story is genuinely hard
  (libei / ydotool); deferred from v1 for that reason. (dossier §8)
- **Sync** — git-tracked vault or a dedicated service. The `PromptStore` trait is
  the intended seam (v1 ships `FsPromptStore`).

---

## Notes carried forward from v1

- **Dogfood before planning.** `docs/plans/v1.md` §945: "Eat-own-dogfood for a week
  before any v1.x work." This roadmap is a parking lot, not a commitment.
- **Seam discipline.** A forward-compat seam is not built until a phase explicitly
  builds *and tests* it — v1's `PromptAction` trait was named in a Phase-1 doc
  comment but silently never built, surfacing only at the Phase 8 tripwire (it was
  remediated then; see `docs/plans/v1.md` §"What actually happened (Phase 8)"). Any
  v2 seam work needs its own task + test gate, not a passing mention.
