use config::{load_from, save_to, Config};
use tempfile::tempdir;

#[test]
fn load_from_missing_file_returns_defaults() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml"); // does not exist
    let cfg = load_from(&path).unwrap();
    assert_eq!(cfg, Config::default());
}

#[test]
fn load_from_valid_file_parses_overrides() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "[hotkey]\nkey = \"KeyP\"\n").unwrap();
    let cfg = load_from(&path).unwrap();
    assert_eq!(cfg.hotkey.key, "KeyP");
    assert_eq!(cfg.hotkey.modifiers, vec!["super", "shift"]); // defaulted
}

#[test]
fn load_from_malformed_file_errors() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "this is = = not toml ][").unwrap();
    assert!(load_from(&path).is_err());
}

#[test]
fn save_then_load_round_trips() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("nested/config.toml"); // parent must be created
    let mut cfg = Config::default();
    cfg.hotkey.key = "KeyJ".into();
    cfg.advanced.focus_settle_ms = 175;
    save_to(&path, &cfg).unwrap();
    let loaded = load_from(&path).unwrap();
    assert_eq!(loaded, cfg);
}
