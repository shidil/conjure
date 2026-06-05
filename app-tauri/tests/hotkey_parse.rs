// Verifies HotkeyConfig (strings) -> tauri_plugin_global_shortcut::Shortcut,
// with a fallback to the v1 default on any unrecognized token so a TOML typo
// can never brick the launcher.
use config::HotkeyConfig;
use tauri_plugin_global_shortcut::{Code, Modifiers};

#[test]
fn parses_super_shift_space() {
    let hk = HotkeyConfig {
        modifiers: vec!["super".into(), "shift".into()],
        key: "Space".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    assert_eq!(s.mods, Modifiers::SUPER | Modifiers::SHIFT);
    assert_eq!(s.key, Code::Space);
}

#[test]
fn parses_alternate_combo() {
    let hk = HotkeyConfig {
        modifiers: vec!["control".into(), "alt".into()],
        key: "KeyP".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    assert_eq!(s.mods, Modifiers::CONTROL | Modifiers::ALT);
    assert_eq!(s.key, Code::KeyP);
}

#[test]
fn unknown_key_falls_back_to_default() {
    let hk = HotkeyConfig {
        modifiers: vec!["super".into()],
        key: "NotAKey".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    // default is SUPER|SHIFT + Space
    assert_eq!(s.key, Code::Space);
    assert_eq!(s.mods, Modifiers::SUPER | Modifiers::SHIFT);
}

#[test]
fn unknown_modifier_falls_back_to_default() {
    let hk = HotkeyConfig {
        modifiers: vec!["meta".into()],
        key: "Space".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    assert_eq!(s.mods, Modifiers::SUPER | Modifiers::SHIFT);
    assert_eq!(s.key, Code::Space);
}

#[test]
fn defaults_to_v1_when_modifiers_empty() {
    let hk = HotkeyConfig {
        modifiers: vec![],
        key: "Space".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    assert_eq!(s.mods, Modifiers::SUPER | Modifiers::SHIFT);
    assert_eq!(s.key, Code::Space);
}

#[test]
fn modifier_case_insensitive() {
    let hk = HotkeyConfig {
        modifiers: vec!["SUPER".into(), "Shift".into()],
        key: "Space".into(),
    };
    let s = prompt_launcher_lib::parse_hotkey(&hk);
    assert_eq!(s.mods, Modifiers::SUPER | Modifiers::SHIFT);
}
