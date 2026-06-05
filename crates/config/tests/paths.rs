use config::config_path;

#[test]
fn config_path_respects_xdg_config_home() {
    // xdg::BaseDirectories reads the process env; set it for this test.
    // (This test owns the env var it sets and removes it at the end.)
    std::env::set_var("XDG_CONFIG_HOME", "/tmp/xdg-test-conjure");
    let p = config_path().unwrap();
    assert!(
        p.ends_with("conjure/config.toml"),
        "expected .../conjure/config.toml, got {p:?}"
    );
    assert!(
        p.starts_with("/tmp/xdg-test-conjure"),
        "expected XDG_CONFIG_HOME honored, got {p:?}"
    );
    std::env::remove_var("XDG_CONFIG_HOME");
}
