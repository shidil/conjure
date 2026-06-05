//! macOS-only shim for frontmost-app capture, focus return, and paste synthesis.
//! Spike-validated 2026-05-26 (~170ms hotkey→paste with 150ms focus-settle).

#[cfg(target_os = "macos")]
mod accessibility;
#[cfg(target_os = "macos")]
mod focus;
#[cfg(target_os = "macos")]
mod paste;

#[cfg(target_os = "macos")]
pub use accessibility::{is_accessibility_granted, prompt_accessibility_grant};
#[cfg(target_os = "macos")]
pub use focus::{capture_frontmost_pid, restore_focus};
#[cfg(target_os = "macos")]
pub use paste::paste_text;
// Phase 7 timing-harness surface: named sleep constants + the contiguous
// work-unit entry point. `time_paste_work` is `#[doc(hidden)]` — it exists so
// the macOS-gated integration test in `tests/timing.rs` (which sees only the
// crate's public API) can wall-clock the real work. Not a supported API.
#[cfg(target_os = "macos")]
pub use paste::{time_paste_work, CLIPBOARD_RESTORE_DELAY, DEFAULT_FOCUS_SETTLE};
