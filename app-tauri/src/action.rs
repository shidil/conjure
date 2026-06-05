//! Concrete `PromptAction` implementations for the running app.
//!
//! v1 ships exactly one: [`PasteAction`]. It lives here in `app-tauri` rather than
//! in `app-core` because pasting is a macOS-effectful operation (it drives
//! `macos-shim`), and `app-core` is a pure types crate that must never depend on
//! `macos-shim`. This is the intended layering: `app-core` defines the abstraction
//! (`PromptAction` + `Context`), `app-tauri` provides the macOS-effectful impl.

use app_core::{Context, PromptAction};
use config::Config;
use std::time::Duration;

/// v1's sole `PromptAction`: restore focus to the previously-frontmost app and
/// synthesize Cmd+V to paste the prompt body. macOS-effectful.
///
/// Behavior contract (preserves the exact observable sequence of the original
/// hardcoded `select_prompt` step 4):
///   - **No pid** (`ctx.focused_app_pid` is `None`): no-op, returns `Ok(())`. The
///     caller (`select_prompt`) owns the no-pid *log + early return*; `PasteAction`
///     also defensively no-ops so it is safe to call regardless. Observable result
///     is identical: nothing is pasted when there's no focus target.
///   - **`restore_focus` returns false**: focus didn't land, so pasting would
///     target the wrong app. We skip the paste and return an `Err` so the caller
///     logs it and — crucially — does NOT `touch` the prompt (nothing was pasted,
///     so `last_used` must not be bumped). This preserves the original
///     observable behavior, where the restore-false branch `return`ed *before* the
///     touch step. It is surfaced as an error (not a panic): `select_prompt` logs
///     and continues.
///   - **`paste_text` fails**: the error is *propagated* via `anyhow::Result`. The
///     caller logs it and continues (and likewise skips the touch). This matches
///     the trait's "errors propagate" contract. The app never crashes because
///     `select_prompt` logs and returns `Ok(())` rather than `?`-propagating.
///
/// On non-macOS this compiles to a stub that returns `Ok(())` (mirrors the
/// existing `cfg` pattern in `commands.rs`), so the crate typechecks on Linux.
///
/// `focus_settle` is threaded in from `config.advanced.focus_settle_ms` at app
/// startup, so it stays a runtime value end-to-end. The timing harness keeps
/// using `macos_shim::DEFAULT_FOCUS_SETTLE` directly so its gate math stays
/// pinned to a *known* delay regardless of what the user has configured.
pub struct PasteAction {
    pub focus_settle: Duration,
}

impl PasteAction {
    /// Build a `PasteAction` from a `Config`, reading the focus-settle delay
    /// from `advanced.focus_settle_ms`.
    pub fn from_config(cfg: &Config) -> Self {
        Self {
            focus_settle: Duration::from_millis(cfg.advanced.focus_settle_ms),
        }
    }
}

impl PromptAction for PasteAction {
    fn execute(&self, ctx: &Context<'_>) -> anyhow::Result<()> {
        let Some(pid) = ctx.focused_app_pid else {
            // No focus target — caller's no-pid branch already logged + returned;
            // defensive no-op here so PasteAction is safe to call unconditionally.
            return Ok(());
        };

        #[cfg(target_os = "macos")]
        {
            let restored = macos_shim::restore_focus(pid);
            if !restored {
                // Surface as an error so the caller skips the touch (nothing was
                // pasted). Caller logs + continues; never a panic.
                anyhow::bail!("restore_focus({pid}) returned false; skipping paste");
            }
            // Propagate paste errors; the caller logs, skips touch, and continues.
            macos_shim::paste_text(&ctx.prompt.body, self.focus_settle)?;
            Ok(())
        }

        #[cfg(not(target_os = "macos"))]
        {
            // Non-macOS fallback so app-tauri typechecks on Linux. `_` to silence
            // unused warnings for the pid we'd otherwise restore focus to.
            let _ = pid;
            Ok(())
        }
    }
}
