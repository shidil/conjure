# Phase 6 prompt for Claude Code (paste this in macOS)

You are continuing work on `prompt-launcher`. Phases 0–5 are complete and on `main` — the global hotkey now fully captures the frontmost app, shows the overlay, fuzzy-searches, and pastes the selected prompt back at the cursor. Your job is **Phase 6 only**: Accessibility onboarding + first-run UX. After Phase 6, a fresh install on a clean machine boots cleanly — it detects a missing Accessibility grant, walks the user to enable it, and bootstraps `~/.prompts/` with example prompts so the library is never empty on day one.

## Mandatory pre-flight (do these first, in order)

1. `cd ~/code/prompt-launcher && git status` — confirm a clean working tree. If dirty, STOP and ask the user.
2. `git pull` — make sure you're at latest `origin/main`.
3. `git log --oneline -8` — the top three commits should be the `feat(phase-5):` / `chore:` series (`wire select_prompt to paste flow`, `hide_overlay clears stashed pid`, `README phase 5 smoke verified`). If you see existing `feat(phase-6):` commits, STOP — phase already done.
4. Read **`AGENTS.md`** — house rules. Especially: TDD, phase-tagged commits (`feat(phase-6): <thing>` / `fix(phase-6): <thing>`), mandatory `.app` bundling + codesign for any manual smoke, locked spike findings, and the **wedge-discipline / out-of-scope** list (no variables, no per-app routing, no Linux).
5. Read **`docs/plans/v1.md`** — the `## Phase 6` section (search for `Phase 6`). Three tasks: 6.1 detect Accessibility, 6.2 first-run onboarding window, 6.3 `~/.prompts/` bootstrap.
6. Read **`crates/macos-shim/src/lib.rs`**, **`focus.rs`**, **`paste.rs`** — you'll add `is_accessibility_granted()` to this crate in Task 6.1. Match the existing `#[cfg(target_os = "macos")]` module + re-export pattern exactly.
7. Read **`app-tauri/src/lib.rs`** — the current `run()` and its `.setup(|app| { ... })` closure. **Critical:** note line ~56 `FsPromptStore::new(root)?`. That constructor already calls `create_dir_all` (see `crates/prompt-store/src/fs_store.rs:46-48`), so `~/.prompts/` **always exists by the time the store is built**. This has a direct consequence for Task 6.3 — read that task carefully before writing any bootstrap logic.
8. Read **`crates/prompt-store/src/fs_store.rs`** — confirm `FsPromptStore::new` does `create_dir_all` and `list()` returns `Vec<Prompt>`. The bootstrap "is the library empty?" check keys off `list().is_empty()`, **not** dir existence.
9. Read **`tauri.conf.json`** (in `app-tauri/`) — note the existing `overlay` window definition. You'll add a second `onboarding` window in Task 6.2. Match the existing window config style; the onboarding window is normal-chrome (NOT frameless/transparent like the overlay) — it's a one-time dialog, not the launcher surface.

If anything in steps 6–9 doesn't exist or has a different signature than expected, STOP and surface it — don't paper over it.

## Phase 6 scope (three tasks, three commits)

### Task 6.1 — Detect Accessibility permission (`macos-shim`)

Add `is_accessibility_granted() -> bool` to `macos-shim`, exported the same way `capture_frontmost_pid` / `restore_focus` / `paste_text` are (a `#[cfg(target_os = "macos")]` module fn + `pub use`).

Implementation uses `AXIsProcessTrusted()` from the `ApplicationServices` / `CoreFoundation` framework. The simplest path:

```rust
// In a new crates/macos-shim/src/accessibility.rs, gated #[cfg(target_os = "macos")].
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// True if this process has been granted macOS Accessibility (synthetic-event
/// delivery) permission. Synthetic Cmd+V is silently dropped without it — the
/// load-bearing reason the onboarding flow exists.
pub fn is_accessibility_granted() -> bool {
    // SAFETY: AXIsProcessTrusted takes no args, returns a Boolean, no state.
    unsafe { AXIsProcessTrusted() }
}
```

Link the framework. In `crates/macos-shim/build.rs` (create it if absent) or via a `#[link]` attribute:

```rust
// build.rs
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-lib=framework=ApplicationServices");
    }
}
```

If `objc2-app-kit` / an existing dependency already transitively links `ApplicationServices`, you may not need the explicit link — but add it anyway for robustness; a redundant framework link is harmless. If you find an existing safe binding for `AXIsProcessTrusted` in a crate already in the tree (e.g. via `core-foundation` or `accessibility-sys`), prefer that over the raw `extern "C"` — but **don't add a new dependency just for this one call**; the raw FFI is acceptable and dependency-light.

**TDD:** `AXIsProcessTrusted` reads real OS state, so you can't assert a fixed value in a unit test. What you CAN test:
- The function compiles and is callable on macOS (a `#[cfg(target_os = "macos")] #[test]` that just calls it and asserts the result is a `bool` — `let _: bool = is_accessibility_granted();`). This is a smoke/compile guard, not a behavioral assertion. That's fine and honest — note it as such in a comment.
- Don't try to mock `AXIsProcessTrusted`. The real verification is Task 6.2's manual smoke.

**Verify before committing 6.1:**
- `cargo build -p macos-shim` clean on macOS.
- `cargo clippy -p macos-shim --all-targets -- -D warnings` clean.
- `cargo test -p macos-shim` green.

**Commit:** `feat(phase-6): macos-shim is_accessibility_granted via AXIsProcessTrusted`

### Task 6.2 — First-run onboarding window

On launch, if `is_accessibility_granted()` is `false`, show a small `onboarding` window with a one-line explanation and a button that opens the macOS Accessibility settings pane. If granted, skip it entirely.

**Window definition** (`tauri.conf.json`): add an `onboarding` window alongside `overlay`. Normal chrome (titled, NOT transparent, NOT always-on-top), small (~480×280), centered, `"visible": false` by default — you show it programmatically from `setup` only when the grant is missing.

**Setup-closure wiring** (`app-tauri/src/lib.rs`), inside the existing `.setup(|app| { ... })`:

```rust
#[cfg(target_os = "macos")]
{
    if !macos_shim::is_accessibility_granted() {
        if let Some(win) = app.get_webview_window("onboarding") {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}
```

Put this **after** `set_activation_policy(Accessory)` but it can be before or after the store setup — keep it grouped with the window/permission concerns.

**The "open settings" command.** Add a Tauri command `open_accessibility_settings`:

```rust
#[tauri::command]
pub fn open_accessibility_settings() -> Result<(), String> {
    // x-apple URL deep-links straight to the Accessibility pane.
    open::that("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .map_err(|e| e.to_string())
}
```

Add the `open` crate to `app-tauri/Cargo.toml` (it's the de-facto cross-platform "open a URL/file with the default handler" crate; macOS-only use here is fine). Register the command in the `generate_handler!` list next to `search`, `select_prompt`, `hide_overlay`.

Optionally add a `recheck_accessibility` command returning `is_accessibility_granted()` so the onboarding webview can poll after the user toggles the setting and auto-dismiss + reveal nothing (the overlay stays hidden until hotkey). Keep it simple — a "I've enabled it, continue" button that calls `recheck_accessibility`, and if true closes the onboarding window, is enough. Don't build a polling loop unless the button-driven recheck feels bad in smoke.

**Onboarding webview.** Add a minimal `onboarding.html` (+ tiny TS if your Vite setup needs an entry — match how `overlay` is wired in `tauri.conf.json` and the Vite config). Content: one sentence ("Prompt Launcher needs Accessibility permission to paste into other apps."), an "Open Settings" button (`invoke('open_accessibility_settings')`), and an "I've enabled it" button (`invoke('recheck_accessibility')` → on `true`, `getCurrentWindow().hide()`). **Consume `docs/DESIGN.md` tokens** for colors/spacing/contrast — this is user-facing chrome and the DESIGN.md CI gate ("zero WCAG warnings") applies. Run `npx -y @google/design.md lint docs/DESIGN.md` if you touch the spec; you shouldn't need to change the spec, just consume its tokens.

**TDD:** the window-show and command-registration are integration-level (need a real Tauri runtime), so unit tests here are thin. Test what's pure:
- `open_accessibility_settings` constructs the correct URL string — if you extract the URL into a `const ACCESSIBILITY_SETTINGS_URL: &str`, a trivial test asserts it equals the expected `x-apple.systempreferences:...` value. Low-value but cheap and guards against a typo in the deep-link (which would silently open nothing).
- Everything else is Task 6.2's manual smoke (fresh-grant simulation below).

**Verify before committing 6.2:**
- `cargo build --workspace` clean.
- `cargo clippy --workspace --all-targets -- -D warnings` clean.
- `cargo test --workspace` green.
- Frontend builds: `npm run build` (or your Vite build) clean.

**Commit:** `feat(phase-6): first-run onboarding window for Accessibility grant`

### Task 6.3 — First-run `~/.prompts/` bootstrap

The plan says "if `~/.prompts/` doesn't exist, create it + drop 3 example files." **But `FsPromptStore::new` already `create_dir_all`s the root** (verified in pre-flight step 7), so "directory doesn't exist" is the wrong predicate — by the time you could check it, the store constructor has already made it. **Use "the library is empty" as the bootstrap trigger instead**: bootstrap iff `store.list().is_empty()` right after constructing the store.

This is the correct semantic anyway — a user who deleted all their prompts but kept the dir should arguably get examples back; a user with even one prompt should never be touched. Implement it as "empty library → seed examples," and add a one-line comment explaining why the predicate is emptiness-not-existence (so the next reader doesn't "fix" it back to a dir-existence check and reintroduce the bug).

**Embed the three example prompts** via `include_str!` so they ship in the binary (no runtime asset path):

- `shared/quick-summarize.md`
- `claude/code-review.md`
- `shared/explain-this-error.md`

Create these three under `app-tauri/assets/example-prompts/` (or wherever fits the existing tree — check if there's already an `assets/` convention) as real `.md` files with proper frontmatter matching what `crates/prompt-store/src/parser.rs` expects (read the parser to get the exact frontmatter schema — title, tags, last_used, etc. — don't guess the field names). Then `include_str!` them.

**Bootstrap fn** (in `commands.rs` or a small `bootstrap.rs` module — your call, keep it near `AppState`):

```rust
/// Seed the prompt library with bundled examples when it's empty. Triggered on
/// emptiness (NOT dir-existence) because FsPromptStore::new already create_dir_all's
/// the root, so "dir missing" is never observable here.
pub fn bootstrap_examples_if_empty(store: &FsPromptStore) -> std::io::Result<()> {
    if !store.list().is_empty() {
        return Ok(());
    }
    let root = store.root();
    // Write each example to its subdir, creating parent dirs as needed.
    // include_str! the three files; map each to its relative path under root.
    // ... std::fs::create_dir_all(parent) + std::fs::write(path, contents) ...
    Ok(())
}
```

Call it in `setup` right after `FsPromptStore::new(root)?` and before `app.manage(...)`. Log (eprintln) on failure but **don't** fail app launch — a bootstrap write error shouldn't brick the app; the user can hand-author prompts.

**TDD:** this one IS properly unit-testable — it's pure filesystem logic over a temp dir:
- `bootstrap_examples_if_empty` over a fresh empty temp store creates exactly the three expected files at the expected relative paths, and a subsequent `store.list()` returns 3 prompts.
- Running it a second time (now non-empty) is a no-op — assert the count stays 3 and that it doesn't overwrite (e.g. `touch` one example's mtime / edit its body, re-run, assert unchanged).
- The three embedded files parse cleanly: after bootstrap, `store.list()` returns 3 prompts with non-empty titles/bodies (guards against a malformed-frontmatter example file shipping).

Mirror the temp-dir test style already used in `prompt-store`'s tests (`tempfile::tempdir()`).

**Verify before committing 6.3:**
- `cargo test --workspace` green (3+ new bootstrap tests).
- `cargo clippy --workspace --all-targets -- -D warnings` clean.

**Commit:** `feat(phase-6): bootstrap ~/.prompts/ with example prompts when library is empty`

### Manual smoke (the Phase 6 gate) — fresh-install simulation

No code; you bundle and simulate a clean machine. This is the gate per `docs/plans/v1.md`:

> Fresh-install simulation works: app launches, prompts for Accessibility, user grants, app continues. `~/.prompts/` is auto-created with example content.

```bash
cargo tauri build
codesign --force --deep --sign - target/release/bundle/macos/prompt-launcher.app
```

**Simulate a fresh machine (back up first!):**

```bash
# 1. Back up your real library and current grant so you can restore.
mv ~/.prompts ~/.prompts.bak 2>/dev/null || true
# 2. Revoke Accessibility for prompt-launcher:
#    System Settings → Privacy & Security → Accessibility → remove/​toggle-off prompt-launcher
```

Then:

1. **First-run onboarding:** `open target/release/bundle/macos/prompt-launcher.app`. The onboarding window should appear (because grant is revoked). Click "Open Settings" → the Accessibility pane opens. Toggle prompt-launcher on. Click "I've enabled it" → onboarding window dismisses.
2. **Bootstrap:** confirm `~/.prompts/` now contains the three examples:
   - `ls -R ~/.prompts` → `shared/quick-summarize.md`, `claude/code-review.md`, `shared/explain-this-error.md`.
   - `cat` one and confirm frontmatter + body look right.
3. **End-to-end still works:** hotkey (Cmd+Shift+Space) → search for one of the example prompts → Enter → paste lands in a Terminal/TextEdit window (Phase 5 regression check — the examples give you something to paste immediately).
4. **Already-granted path:** quit the app, relaunch. Onboarding should NOT appear (grant is now present). The overlay stays hidden until hotkey.
5. **Non-empty no-clobber:** with the three examples present, quit + relaunch → confirm bootstrap didn't duplicate or overwrite (still exactly three, your `last_used` from the smoke paste in step 3 preserved).

**Restore your real environment when done:**

```bash
rm -rf ~/.prompts            # remove the bootstrapped examples
mv ~/.prompts.bak ~/.prompts # restore your real library
```

**Update README.md:** flip Phase 6 from ⏳ to ✅ in the phase checklist.

**Commit:** `chore: README phase 6 fresh-install simulation verified`

(No code change in this commit — just the README, attesting the gate.)

## What NOT to do

- **Don't implement Phase 7 or 8.** No timing harness, no CI workflow, no final-polish README rewrite. Phase 6 is onboarding + bootstrap only.
- **Don't change the bootstrap predicate back to dir-existence.** It's emptiness-based on purpose (see Task 6.3). If you find yourself writing `if !root.exists()`, stop — `FsPromptStore::new` already created it.
- **Don't add a polling/watcher loop for the Accessibility grant.** A button-driven `recheck_accessibility` is sufficient for v1. Auto-poll is v1.x.
- **Don't pull in a heavyweight accessibility crate** just for `AXIsProcessTrusted`. Raw `extern "C"` + a framework link is the dependency-light path. The `open` crate for settings-deep-link is fine (it's small and the standard choice).
- **Don't make the onboarding window frameless/transparent/always-on-top.** That's the overlay's identity; onboarding is a normal one-time dialog.
- **Don't expand the example prompts into a "starter pack" of 10.** Three, exactly as the plan names them. Curation is the user's job; three is enough to prove the loop on day one.
- **Don't `git push`.** Local commits only — user pushes from their machine.
- **Don't add tracing/logging crates.** `eprintln!` remains sufficient for Phase 6.

## Reporting back

When all four commits are in (three `feat`/one `chore`):

1. `git log --oneline -8` — three new `feat(phase-6):` + one `chore:` on top of the Phase 5 head.
2. `cargo test --workspace` final count (should be Phase 5 count + the bootstrap tests + thin 6.1/6.2 guards).
3. Smoke results: did onboarding appear on revoked grant? did "Open Settings" deep-link work? did the three examples bootstrap? did the already-granted relaunch skip onboarding? did non-empty relaunch avoid clobbering?
4. Any deviations from this prompt and why — especially if `AXIsProcessTrusted` needed a different link path, or if the existing tree already had a safe binding you used instead.

If you hit a blocker — `AXIsProcessTrusted` won't link, the onboarding window won't show from `setup`, the deep-link URL opens the wrong pane, or bootstrap writes land in the wrong place — STOP and surface it with the exact error/observation. Don't paper over it.
