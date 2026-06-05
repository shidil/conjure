use std::thread;
use std::time::Duration;

use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// kVK_ANSI_V virtual keycode for the V key on macOS.
/// enigo 0.2 Key::Unicode('v') traps with SIGTRAP when Cmd is held.
const KVK_ANSI_V: u16 = 9;

/// Default focus-settle delay before synthesizing Cmd+V.
///
/// 150ms is empirically tuned (spike-validated); 30–60ms produces misses
/// because the previously-focused app has not fully reclaimed key focus yet.
/// v1.1 makes the runtime value configurable via `config.advanced.focus_settle_ms`,
/// but the **default constant** is preserved so the timing harness can keep
/// subtracting a *known* value from any wall-clock window — production may
/// vary it; the gate math must not.
pub const DEFAULT_FOCUS_SETTLE: Duration = Duration::from_millis(150);

/// Delay after the synthetic paste before restoring the prior clipboard.
///
/// 200ms (spike-validated) lets the target app's paste handler read the
/// clipboard before we overwrite it back to the user's prior contents.
/// Named so the timing harness can account for it explicitly.
pub const CLIPBOARD_RESTORE_DELAY: Duration = Duration::from_millis(200);

/// Set the clipboard to `text`. The first half of the paste work unit; split
/// out so the timing harness can wall-clock the work (clipboard set + Cmd+V
/// synthesis) without the intentional sleeps that bracket it in [`paste_text`].
fn set_clipboard(clipboard: &mut Clipboard, text: &str) -> anyhow::Result<()> {
    clipboard.set_text(text)?;
    tracing::debug!("clipboard set");
    Ok(())
}

/// Construct an Enigo and synthesize a single Cmd+V. The second half of the
/// paste work unit; contains **no** intentional sleeps.
///
/// The Meta (Cmd) modifier is held across the V keypress. If the V click or
/// any later step fails, we MUST still release Meta — otherwise the Cmd key
/// stays physically held at the OS level, which wedges the entire system
/// (every subsequent keystroke is interpreted Cmd-modified), not just this
/// app. So once Meta is pressed, the press-V/release-Meta pair runs inside a
/// closure whose error is captured *after* an unconditional Meta release.
fn synthesize_paste() -> anyhow::Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;
    enigo.key(Key::Meta, Direction::Press)?;

    // Everything between the Meta press and release goes here. Any error is
    // held until after we have released Meta below — never early-return with
    // the modifier still down.
    let held = enigo.key(Key::Other(KVK_ANSI_V as u32), Direction::Click);

    // Unconditional release: runs whether or not the V click succeeded.
    let released = enigo.key(Key::Meta, Direction::Release);

    held?;
    released?;
    tracing::debug!("cmd+v synthesized");
    Ok(())
}

pub fn paste_text(text: &str, focus_settle: Duration) -> anyhow::Result<()> {
    let mut clipboard = Clipboard::new()?;
    let prior = clipboard.get_text().ok();

    // ORDERING PRESERVED verbatim from the pre-refactor inline version:
    //   get prior -> set clipboard -> sleep(focus_settle) -> Cmd+V -> sleep+restore.
    set_clipboard(&mut clipboard, text)?;

    // Wait for focus to settle before synthesizing Cmd+V. Default 150ms (spike);
    // production passes the value from config.advanced.focus_settle_ms.
    thread::sleep(focus_settle);
    synthesize_paste()?;

    // Restore prior clipboard after paste settles (200ms — spike).
    if let Some(prior) = prior {
        thread::sleep(CLIPBOARD_RESTORE_DELAY);
        clipboard.set_text(prior)?;
        tracing::debug!("clipboard restored");
    }
    Ok(())
}

/// Timing-harness entry point: runs exactly the paste **work unit** —
/// `set_clipboard` immediately followed by `synthesize_paste`, with **no**
/// focus-settle or restore sleeps between or around them — against a
/// caller-provided clipboard, so the caller can wall-clock just the work
/// window the latency gate cares about (spike measured ~170ms here).
///
/// This is a *controlled measurement* of the same two operations
/// [`paste_text`] performs, contiguously, rather than a re-entry into
/// `paste_text`'s exact production sequence (which interleaves the 150ms
/// focus-settle sleep between the clipboard set and the Cmd+V synthesis). The
/// production ordering in `paste_text` is unchanged. Exposed (doc-hidden) only
/// so the macOS-gated `tests/timing.rs` — which sees only the crate's public
/// surface — can drive the real work. Not part of the supported API.
#[doc(hidden)]
pub fn time_paste_work(clipboard: &mut Clipboard, text: &str) -> anyhow::Result<()> {
    set_clipboard(clipboard, text)?;
    synthesize_paste()
}
