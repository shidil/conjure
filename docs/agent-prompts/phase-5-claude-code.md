# Phase 5 prompt for Claude Code (paste this in macOS)

You are continuing work on `prompt-launcher`. Phases 0–4 are complete and on `main`. Your job is **Phase 5 only**: the end-to-end paste flow. After Phase 5, the global hotkey will fully replace text in the prior frontmost app's input.

## Mandatory pre-flight (do these first, in order)

1. `cd ~/code/prompt-launcher && git status` — confirm a clean working tree. If dirty, STOP and ask the user.
2. `git pull` — make sure you're at latest `origin/main`.
3. `git log --oneline -8` — last three commits should include the `feat(phase-4):` series and end above them. If you see existing `feat(phase-5):` commits, STOP — phase already done.
4. Read **`AGENTS.md`** — house rules. Especially: TDD, phase-tagged commits (`feat(phase-5): <thing>` / `fix(phase-5): <thing>`), mandatory `.app` bundling + codesign for any manual smoke, locked spike findings (150ms focus-settle, `Key::Other(9)`, etc.).
5. Read **`docs/plans/v1.md`** — the `## Phase 5` section (search the file for `Phase 5`). Three tasks, one commit each.
6. Read **`app-tauri/src/lib.rs`** — the current hotkey handler. Note it has no pid-capture step yet. You'll modify it.
7. Read **`app-tauri/src/commands.rs`** — the current `select_prompt` has a `// PHASE 5:` marker telling you exactly what to land. The marker block must be replaced by real code in Task 5.1.
8. Read **`crates/macos-shim/src/focus.rs`** and **`crates/macos-shim/src/paste.rs`** — the shim functions you'll wire. APIs are already done; you're a consumer.
9. Read **`crates/prompt-store/src/fs_store.rs`** — confirm `FsPromptStore::touch(&self, id: &str) -> Result<()>` exists. It does, and Phase 5 calls it best-effort.

If anything in steps 4–9 doesn't exist or has a different signature than expected, STOP and surface it — don't paper over it.

## Phase 5 scope (three tasks, three commits)

### Task 5.1 — Wire the paste flow end-to-end

**State change in `app-tauri/src/commands.rs`:**

Extend `AppState` with a stashed-pid slot:

```rust
pub struct AppState {
    pub search: Mutex<Search>,
    pub store: Arc<FsPromptStore>,           // already there
    pub stashed_pid: Mutex<Option<i32>>,     // NEW
}
```

If `store` is currently held by value (not `Arc`), keep it as-is — `Arc` is only required if you need to clone the handle into the hotkey closure. Use whatever is already in the file.

**Hotkey handler change in `app-tauri/src/lib.rs`:**

Before `win.show()` in the existing `with_handler` closure:

```rust
if let Some(pid) = macos_shim::capture_frontmost_pid() {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut slot) = state.stashed_pid.lock() {
            *slot = Some(pid);
        }
    }
}
```

Put this BEFORE `win.show()` — once the overlay shows, our process becomes frontmost and the pid is gone. Failure to capture is a no-op (covered by Task 5.2's "missing-pid is a no-op" rule).

**`select_prompt` rewrite in `commands.rs`:**

Replace the `// PHASE 5:` marker block with:

```rust
#[tauri::command]
pub async fn select_prompt(
    state: tauri::State<'_, AppState>,
    app: tauri::AppHandle,
    id: String,
) -> Result<(), String> {
    let prompt = state.store.list().into_iter().find(|p| p.id == id);
    let Some(prompt) = prompt else {
        return Err(format!("no prompt with id {id}"));
    };

    // 1. Hide overlay first so focus return has a target.
    if let Some(win) = app.get_webview_window("overlay") {
        win.hide().map_err(|e| e.to_string())?;
    }

    // 2. Take the stashed pid (clears it so a missing-pid second invocation is a no-op).
    let pid = state.stashed_pid.lock().ok().and_then(|mut s| s.take());

    // 3. Restore focus → paste. Both are no-ops if pid is None (Task 5.2).
    if let Some(pid) = pid {
        let restored = macos_shim::restore_focus(pid);
        if !restored {
            eprintln!("phase-5: restore_focus({pid}) returned false; skipping paste");
            return Ok(());
        }
        if let Err(e) = macos_shim::paste_text(&prompt.body) {
            eprintln!("phase-5: paste_text failed: {e}");
            return Ok(());
        }
    } else {
        eprintln!("phase-5: no stashed pid; nothing to paste into (likely cold-start or rapid re-show)");
        return Ok(());
    }

    // 4. Best-effort touch. Log on failure, never propagate.
    if let Err(e) = state.store.touch(&prompt.id) {
        eprintln!("phase-5: touch({}) failed: {e}", prompt.id);
    }

    Ok(())
}
```

**Why this order:**
- Hide-then-restore-focus is the spike-verified sequence. Reversing them lets the overlay steal focus back from the target app.
- Pid is consumed (`take()`) per plan's "Clear the stashed pid" step. Prevents a second `select_prompt` call (which shouldn't happen, but defensive) from pasting into the wrong app.
- `restore_focus(pid)` returning `false` means the target process is gone (user quit it). Logging + early return is correct; don't try to paste into nothing.
- `touch` failure is logged, not propagated — per plan "best-effort; log on failure."

**TDD:**

The paste itself can't be unit-tested without a real macOS app to paste into (that's Task 5.3 manual smoke). But you CAN unit-test:

- `select_prompt` with `stashed_pid = None` returns `Ok(())` and logs the no-stash message (use a captured eprintln or just `// no panic` is fine). Don't actually call `macos_shim::paste_text` in this test path.
- Pid is cleared after a successful selection (set pid, call select_prompt with a known id, assert slot is `None` after).
- Pid is cleared even on the "missing-id" error path? **No — current code returns early before pid take. That's correct: if the user picks an invalid id, the next valid select_prompt should still paste.** Don't change that.

Write these as `#[tokio::test]` (or `#[test]` if the existing test harness in this file is sync) in the existing `#[cfg(test)] mod tests` block. Mirror the style of the existing Phase 4 tests for `run_search`. To test without invoking the real `paste_text`, you'll need to gate the paste call behind a trait or feature flag — **don't do that**. Instead, just test the `stashed_pid = None` path which returns before reaching paste, and test the pid-clearing invariant with a manually-constructed `AppState`. Skip testing the happy path at unit level; Task 5.3 is the happy-path verification.

**Verify before committing 5.1:**
- `cargo test --workspace` green (Phase 4's tests + your two new ones).
- `cargo clippy --workspace --all-targets -- -D warnings` clean.
- `cargo build --workspace` clean.

**Commit:** `feat(phase-5): wire select_prompt to paste flow (capture pid → hide → restore → paste → touch)`

### Task 5.2 — Esc dismisses without paste; missing-pid is a no-op

Most of 5.2 is already structurally in place from 5.1 (the `pid = None` branch). What's left:

**Esc path:** `hide_overlay` is already wired and called by the UI on Esc. But after Phase 5 it should ALSO clear the stashed pid — otherwise an Esc → hotkey-again → select sequence could paste into the *wrong* (now-stale) pid.

Modify `hide_overlay` in `commands.rs`:

```rust
#[tauri::command]
pub fn hide_overlay(
    state: tauri::State<'_, AppState>,
    window: tauri::Window,
) -> Result<(), String> {
    // Esc-style dismissal: clear stashed pid so a subsequent hotkey-fire stashes fresh.
    if let Ok(mut slot) = state.stashed_pid.lock() {
        *slot = None;
    }
    window.hide().map_err(|e| e.to_string())
}
```

The frontend `invoke('hide_overlay')` call signature is unchanged (Tauri injects `state` and `window`).

**TDD:** add a unit test that calling `hide_overlay`'s pid-clearing logic against an `AppState` with a set pid leaves the slot `None`. Same caveat as 5.1 — you'll be testing the state-clearing helper, not the `window.hide()` part (which requires a real Tauri app handle).

If extracting the pid-clear into a small helper makes the test cleaner, do so:

```rust
fn clear_stashed_pid(state: &AppState) {
    if let Ok(mut slot) = state.stashed_pid.lock() {
        *slot = None;
    }
}
```

…and call it from both `hide_overlay` and the no-pid branch of `select_prompt` (idempotency — `take()` already clears, but calling `clear_stashed_pid` after a logged-and-bailed paste is harmless and explicit).

**Verify before committing 5.2:**
- `cargo test --workspace` green.
- `cargo clippy --workspace --all-targets -- -D warnings` clean.

**Commit:** `feat(phase-5): hide_overlay clears stashed pid (Esc-safe sequencing)`

### Task 5.3 — Manual smoke against Terminal, TextEdit, browser

This is the gate. No code; you bundle and run.

```bash
cargo tauri build
codesign --force --deep --sign - target/release/bundle/macos/prompt-launcher.app
open target/release/bundle/macos/prompt-launcher.app
```

If the app needs Accessibility permission and the first-run flow isn't there yet (that's Phase 6), grant it manually:

> System Settings → Privacy & Security → Accessibility → toggle on for `prompt-launcher`

**Smoke script** — run all three; ensure `~/.prompts/shared/` has at least one test prompt with a recognizable body (e.g. `phase-5-smoke-test-paste-target` as the body).

1. **Terminal.app**: focus a Terminal window with cursor at a prompt. Press Cmd+Shift+Space. Type a query that matches the test prompt. Arrow to it, Enter. Verify the body lands at the Terminal prompt (not in the overlay, not in another window).
2. **TextEdit.app**: open a blank document, place cursor mid-line. Hotkey → query → Enter. Verify paste lands at cursor position.
3. **Browser** (Chrome/Safari/Arc — pick whatever you use): focus a text input on any page (Google search bar works). Hotkey → query → Enter. Verify paste lands in the input.

**Also test the no-pid path:**

4. From the Finder (or any state where the overlay is what just had focus), press the hotkey, dismiss with Esc, press hotkey again, pick a prompt. Should log `phase-5: no stashed pid` and NOT crash. Console output via `Console.app` filtered to `prompt-launcher` or run the bundled binary directly from terminal with `target/release/bundle/macos/prompt-launcher.app/Contents/MacOS/prompt-launcher`.

**Latency observation:**

The plan's gate is `~170ms perceived latency`. Eyeball it: the gap between pressing Enter and seeing the text land should feel essentially instant. If it's >300ms or has a visible stutter, log a `fix(phase-5):` note (don't tune unless it's actually broken; the 150+200ms delays are spike-validated).

**Touch verification:**

After a successful smoke run, `cat ~/.prompts/shared/<your-test-prompt>.md` (or whichever you picked) — frontmatter's `last_used:` field should now have a fresh timestamp. If it's unchanged, `touch` failed silently — check console for `phase-5: touch(...) failed`.

**Update README.md:** flip Phase 5 from ⏳ to ✅ in the phase checklist.

**Commit:** `chore: README phase 5 smoke verified across Terminal/TextEdit/browser`

(No code change in this commit — just the README. The spike-verified gates are what you're attesting to.)

## Phase 5 gate (per `docs/plans/v1.md`)

> End-to-end flow works in three apps. Logs show ~170ms perceived latency on the dev box.

You attest to this by completing Task 5.3.

## What NOT to do

- **Don't implement Phase 6.** No Accessibility detection, no first-run window, no `~/.prompts/` bootstrap. If Accessibility isn't granted, you grant it manually for the smoke run.
- **Don't tune the 150ms focus-settle or 200ms clipboard-restore delays.** They're spike-validated; the AGENTS.md "Locked-in spike findings" section enumerates them.
- **Don't add an abstraction over `paste_text` for testing.** The unit tests in 5.1/5.2 test the state-management slices, not the paste itself. Manual smoke is the contract for the paste working.
- **Don't `git push`.** Local commits only — user pushes from their machine.
- **Don't add tracing/logging crates.** `eprintln!` is sufficient for Phase 5; structured logging is a v1.x polish item, not in scope.
- **Don't pre-stage Phase 6 seams.** Resist the temptation to "while I'm here, add an `is_accessibility_granted()` stub" — it has its own task in 6.1.

## Reporting back

When all three tasks are committed:

1. `git log --oneline -6` — should show three new `feat(phase-5):` / `chore:` commits on top of the previous Phase 4 head.
2. `cargo test --workspace` final count (should be old count + 2–3 new tests).
3. Smoke results: which apps you tested, observed latency, whether `last_used:` updated.
4. Any deviations from this prompt and why.

If you hit a blocker — hotkey handler can't access `AppState`, `restore_focus` returns false in all apps (Accessibility?), paste lands in the wrong app — STOP and surface it with the exact error/observation. Don't paper over it.
