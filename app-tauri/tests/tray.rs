// Phase E: pure tests for the tray menu id -> action mapper. The tray builder
// itself + the actual `open <path>` spawn are macOS-only visual-verify (see
// the handoff doc); these tests pin the stable ids so a typo in a menu id
// can never silently route Quit to Settings.
use prompt_launcher_lib::tray::{tray_action_for, TrayAction};

#[test]
fn maps_known_menu_ids() {
    assert_eq!(tray_action_for("settings"), Some(TrayAction::Settings));
    assert_eq!(
        tray_action_for("open-library"),
        Some(TrayAction::OpenLibrary)
    );
    assert_eq!(tray_action_for("quit"), Some(TrayAction::Quit));
}

#[test]
fn unknown_id_yields_none() {
    assert_eq!(tray_action_for(""), None);
    assert_eq!(tray_action_for("unknown"), None);
    assert_eq!(tray_action_for("Settings"), None); // case-sensitive
}
