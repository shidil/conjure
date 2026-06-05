// Plumbing test for Phase D: PasteAction carries a runtime focus-settle
// Duration derived from config.advanced.focus_settle_ms. The actual paste
// timing is Mac-authoritative (see crates/macos-shim/tests/timing.rs).
use config::{AdvancedConfig, Config};
use std::time::Duration;

#[test]
fn paste_action_from_config_uses_configured_focus_settle() {
    let cfg = Config {
        advanced: AdvancedConfig {
            focus_settle_ms: 175,
        },
        ..Config::default()
    };
    let action = prompt_launcher_lib::action::PasteAction::from_config(&cfg);
    assert_eq!(action.focus_settle, Duration::from_millis(175));
}

#[test]
fn paste_action_from_default_config_uses_v1_default() {
    let action = prompt_launcher_lib::action::PasteAction::from_config(&Config::default());
    assert_eq!(action.focus_settle, Duration::from_millis(150));
}
