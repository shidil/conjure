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

## v1.1 — incremental polish (no new architecture)

These extend the shipped core. None require re-litigating v1's design.

### Settings & configurability
The anchor work: a settings window. Most items below are cheap *once it exists*.

- **Configurable hotkey** — replace the hard-coded `Cmd+Shift+Space`. The cost is
  not the binding but the **hotkey-conflict-detection UI** (`docs/plans/v1.md`
  §994). This is the feature that justifies building a settings window.
- **Configurable storage path** — let `~/.prompts/` be relocated (e.g. to a synced
  folder). Trivial once settings exist. (`docs/plans/v1.md` §253)
- **Configurable focus-settle delay** — expose the empirically-tuned 150ms constant
  as a *hidden* advanced override; only matters if a machine misses pastes. Ship
  hidden, not user-facing. (`docs/plans/v1.md` §253, §994)

### UX polish
- **Tray icon** — deliberately skipped at v1 ship. Dossier inclined toward it
  ("~30 min of Tauri code", dossier §125). Gives a visible "is it running?"
  affordance + quit/settings menu. **Cheapest, most visible first increment.**
- **Clipboard-manager opt-out** — detect Maccy / Paste / Alfred and skip the
  clipboard stash when present, so prompts don't pollute clipboard history. Real
  daily annoyance for anyone running a clipboard manager; self-contained.
  (dossier §224)
- **Light theme** — token overrides already scoped in `docs/DESIGN.md` §343
  ("deferred — v1.x"). Mechanical once wanted.
- **Accessibility-grant auto-poll** — replace the button-driven
  `recheck_accessibility` with an auto-poll so the onboarding window self-dismisses
  the moment the grant lands. Small first-run nicety.
  (`docs/agent-prompts/phase-6-claude-code.md` §211)

### Distribution
- **Real Developer ID signing + notarization** — required the moment the app goes
  to anyone but its author. Ad-hoc signing satisfies TCC for personal use;
  notarization is the gate for *sharing*. Highest-leverage item if distribution
  ever matters. (`docs/plans/v1.md` §993)

### Engineering hygiene
- **Structured logging** — swap the `eprintln!("phase-N: …")` calls for a real
  `tracing` setup. Pure polish; do it when the phase-tagged logs feel noisy.
  (`docs/agent-prompts/phase-5-claude-code.md` §219)

### Suggested v1.1 cut (in order)
1. Tray icon
2. Clipboard-manager opt-out
3. Settings window → configurable hotkey + storage path

A coherent "make the daily driver nicer" release. **Notarization is separate** —
pull it forward only if you decide to share the app.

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
