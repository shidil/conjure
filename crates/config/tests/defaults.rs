use config::Config;

#[test]
fn empty_toml_yields_v1_defaults() {
    let cfg: Config = toml::from_str("").unwrap();
    assert_eq!(cfg.hotkey.modifiers, vec!["super", "shift"]);
    assert_eq!(cfg.hotkey.key, "Space");
    assert_eq!(cfg.storage.prompts_path, "~/.prompts");
    assert_eq!(cfg.advanced.focus_settle_ms, 150);
}

#[test]
fn partial_toml_fills_missing_fields_from_defaults() {
    // Only the hotkey key overridden; everything else must default.
    let cfg: Config = toml::from_str(
        r#"
        [hotkey]
        key = "KeyP"
    "#,
    )
    .unwrap();
    assert_eq!(cfg.hotkey.key, "KeyP");
    assert_eq!(cfg.hotkey.modifiers, vec!["super", "shift"]); // still default
    assert_eq!(cfg.storage.prompts_path, "~/.prompts"); // still default
    assert_eq!(cfg.advanced.focus_settle_ms, 150); // still default
}

#[test]
fn config_default_matches_empty_toml() {
    assert_eq!(Config::default(), toml::from_str::<Config>("").unwrap());
}
