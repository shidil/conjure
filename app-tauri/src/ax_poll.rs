//! Phase F: auto-poll the macOS Accessibility grant so the onboarding window
//! self-dismisses the moment the user toggles Conjure on in System Settings —
//! no second click on the webview's "I've enabled it" button required.
//!
//! Design notes:
//! - The poll is fired from Rust (window ops are capability-gated for the
//!   webview, see AGENTS.md Tauri 2 ACL note; routing through Rust avoids
//!   needing a capabilities/ set).
//! - Polls at ~1Hz — this is a human-in-the-loop system-settings toggle, not
//!   a hot path.
//! - Stops the moment grant lands OR the window is hidden by another path
//!   (user-dismissed, future replacement, etc.) so there's no leaked timer.
//!
//! The pure decision table lives in `next_poll_decision` so its truth table
//! is unit-tested in `tests/ax_poll.rs`. The actual async loop + window ops
//! sit in `start_ax_poll` and are Mac-only (visual-verify).

/// What the polling loop should do at the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollDecision {
    /// Grant still missing, window still up — sleep and check again.
    Continue,
    /// Grant has landed — hide the onboarding window and stop polling.
    Dismiss,
    /// Window is no longer visible — stop polling (no leaked timer).
    Stop,
}

/// Decide the loop's next move given (current grant state, current visibility).
pub fn next_poll_decision(granted: bool, visible: bool) -> PollDecision {
    if !visible {
        return PollDecision::Stop;
    }
    if granted {
        return PollDecision::Dismiss;
    }
    PollDecision::Continue
}

/// Spawn the background AX-grant poll for the onboarding window. Idempotent:
/// if a poll is already in flight (`AppState.ax_polling`), this call is a
/// no-op so multiple show()s of the onboarding window don't stack timers.
///
/// The poll runs at 1Hz; when [`next_poll_decision`] returns `Dismiss` the
/// onboarding window is hidden Rust-side and the loop ends. `Stop` (window
/// no longer visible) ends the loop without touching the window.
#[cfg(target_os = "macos")]
pub fn start_ax_poll(app: tauri::AppHandle) {
    use std::sync::atomic::Ordering;
    use std::thread;
    use std::time::Duration;
    use tauri::Manager;

    // Take the polling flag from AppState; bail if a poll is already running.
    let Some(state) = app.try_state::<crate::commands::AppState>() else {
        return;
    };
    if state
        .ax_polling
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return; // already polling
    }

    // Dedicated OS thread — the work is one syscall + a Mutex per second, well
    // under any rate that needs an async runtime.
    thread::spawn(move || {
        loop {
            // 1Hz: a human-rate poll for a human-rate toggle.
            thread::sleep(Duration::from_secs(1));

            let Some(win) = app.get_webview_window("onboarding") else {
                break; // window destroyed -> stop
            };
            let visible = win.is_visible().unwrap_or(false);
            let granted = macos_shim::is_accessibility_granted();
            match next_poll_decision(granted, visible) {
                PollDecision::Continue => continue,
                PollDecision::Dismiss => {
                    let _ = win.hide();
                    break;
                }
                PollDecision::Stop => break,
            }
        }

        if let Some(state) = app.try_state::<crate::commands::AppState>() {
            state.ax_polling.store(false, Ordering::SeqCst);
        }
    });
}

/// Non-macOS stub: AX grants don't exist outside macOS, so there's nothing
/// to poll. Kept so `lib.rs::run` compiles on the controller.
#[cfg(not(target_os = "macos"))]
pub fn start_ax_poll(_app: tauri::AppHandle) {}
