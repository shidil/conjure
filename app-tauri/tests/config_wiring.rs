// Pure resolver test — does NOT boot Tauri. Verifies the config→path glue
// for Phase B (storage path).
use config::{Config, StorageConfig};

#[test]
fn prompts_root_uses_configured_path() {
    std::env::set_var("HOME", "/tmp/home-conjure-test");
    let cfg = Config {
        storage: StorageConfig {
            prompts_path: "~/custom-prompts".into(),
        },
        ..Config::default()
    };
    let root = prompt_launcher_lib::resolve_prompts_root(&cfg);
    assert_eq!(
        root,
        std::path::PathBuf::from("/tmp/home-conjure-test/custom-prompts")
    );
}

#[test]
fn prompts_root_leaves_absolute_path_untouched() {
    let cfg = Config {
        storage: StorageConfig {
            prompts_path: "/var/lib/conjure/prompts".into(),
        },
        ..Config::default()
    };
    let root = prompt_launcher_lib::resolve_prompts_root(&cfg);
    assert_eq!(root, std::path::PathBuf::from("/var/lib/conjure/prompts"));
}
