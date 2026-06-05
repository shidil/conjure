// Phase F: pure decision-table tests for the AX auto-poll. The actual timer
// and window ops are Mac-only (visual-verify per the handoff doc); these
// tests pin the truth table so the polling loop can never get into a "stuck
// open with grant live" or "stuck running with window hidden" state.
use prompt_launcher_lib::ax_poll::{next_poll_decision, PollDecision};

#[test]
fn keep_polling_while_visible_and_ungranted() {
    assert_eq!(
        next_poll_decision(false, true),
        PollDecision::Continue,
        "ungranted + visible: keep checking"
    );
}

#[test]
fn dismiss_window_when_grant_lands() {
    assert_eq!(
        next_poll_decision(true, true),
        PollDecision::Dismiss,
        "grant flipped on while visible -> close onboarding + stop"
    );
}

#[test]
fn stop_polling_when_window_hidden_externally() {
    // User-dismissed or already-closed: no reason to keep the timer alive.
    assert_eq!(next_poll_decision(false, false), PollDecision::Stop);
    assert_eq!(next_poll_decision(true, false), PollDecision::Stop);
}
