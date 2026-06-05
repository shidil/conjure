//! Phase 7 timing harness — macOS-only, ignored-by-default.
//!
//! Measures the **work window** of the paste loop — clipboard set + Enigo
//! construction + synthetic Cmd+V — and asserts it completes in
//! `< 220ms` (20ms slack over the spike baseline of ~170ms, bench: 5 cycles,
//! 164–177ms). It deliberately drives [`macos_shim::time_paste_work`], the
//! contiguous work unit, rather than [`macos_shim::paste_text`]: `paste_text`
//! bundles a 150ms `DEFAULT_FOCUS_SETTLE` sleep and a 200ms `CLIPBOARD_RESTORE_DELAY`
//! tail inside itself (350ms of deliberate sleeping), so a naive wall-clock
//! around it would read ~520ms and the latency gate would be meaningless. We
//! time only the real work.
//!
//! ## Why `#[ignore]` by default
//!
//! This test synthesizes real system keyboard events via Enigo / the
//! window-server. It requires a real, interactive macOS window-server session
//! (a logged-in GUI) **and** Accessibility (TCC) permission granted to the
//! running terminal/binary — synthetic Cmd+V is silently dropped otherwise
//! (see the Accessibility note in the repo README / AGENTS.md locked-in
//! findings). It will **NOT** pass on a headless CI runner (GitHub's
//! `macos-latest` has no interactive window-server session and no TCC grant).
//! That is expected: the authoritative latency gate is the manual dev-box
//! runbook in README.md ("Timing gate (Phase 7)"); CI's `timing` job is
//! informational-only.
//!
//! ## Running it
//! ```sh
//! cargo test -p macos-shim --test timing -- --ignored --nocapture
//! ```
//! on a macOS dev box with Accessibility granted to the running terminal.

#![cfg(target_os = "macos")]

use std::time::{Duration, Instant};

use arboard::Clipboard;
use macos_shim::time_paste_work;

/// Number of measured cycles. The spike bench used 5 (164–177ms).
const CYCLES: usize = 5;

/// Latency gate: the work window must complete in under this. 220ms = the
/// spike's ~170ms baseline + 20ms slack.
const GATE: Duration = Duration::from_millis(220);

/// Drive the paste work unit `CYCLES` times against a controlled clipboard,
/// timing **only** the work window each cycle (no focus-settle / restore
/// sleeps are inside `time_paste_work`), and assert the **median** cycle is
/// under the 220ms gate.
///
/// We assert on the median rather than the max so a single scheduler stall
/// (GC pause, Spotlight indexing burst, etc.) on a developer's busy machine
/// doesn't red the gate; the median reflects steady-state latency, which is
/// what the user perceives. The max is printed for visibility (`--nocapture`).
///
/// Ignored by default: see the module docs — needs a real window-server
/// session + Accessibility grant and will not pass on headless CI.
#[test]
#[ignore = "drives real system Cmd+V events; needs an interactive macOS \
            window-server session + Accessibility (TCC) grant. Run manually: \
            cargo test -p macos-shim --test timing -- --ignored --nocapture"]
fn paste_work_under_220ms() {
    // A controlled target: we paste a small, fixed payload. The work window we
    // measure is independent of where the synthetic Cmd+V actually lands.
    const PAYLOAD: &str = "prompt-launcher timing harness payload";

    let mut clipboard = Clipboard::new().expect("clipboard init");

    let mut samples: Vec<Duration> = Vec::with_capacity(CYCLES);
    for cycle in 0..CYCLES {
        let start = Instant::now();
        time_paste_work(&mut clipboard, PAYLOAD).expect("paste work unit");
        let elapsed = start.elapsed();
        eprintln!("cycle {cycle}: work window = {elapsed:?}");
        samples.push(elapsed);

        // Brief inter-cycle gap so the window-server isn't saturated; this is
        // OUTSIDE the timed window and does not affect the measurement.
        std::thread::sleep(Duration::from_millis(50));
    }

    let mut sorted = samples.clone();
    sorted.sort_unstable();
    let median = sorted[sorted.len() / 2];
    let max = *sorted.last().expect("at least one sample");

    eprintln!("median work window = {median:?}, max = {max:?}, gate = {GATE:?}");

    assert!(
        median < GATE,
        "median paste-work window {median:?} exceeded the {GATE:?} latency gate \
         (samples: {samples:?}). Spike baseline was ~170ms over 5 cycles."
    );
}
