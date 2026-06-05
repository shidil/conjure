//! XDG-located, TOML-backed user config for Conjure (v1.1).
//! Pure: no platform or GUI deps. Strings in, strings/numbers out —
//! the parse into tauri/enigo types happens in app-tauri.

use std::path::PathBuf;

use anyhow::Result;

/// Expand a leading `~/` to `$HOME`. Pure string→path; the only platform touch
/// is reading the `HOME` env var. A non-tilde path, or a `~` not at the start,
/// is returned unchanged.
pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(path)
}

/// Resolve `$XDG_CONFIG_HOME/conjure/config.toml`
/// (default `~/.config/conjure/config.toml`) via the `xdg` crate.
///
/// `place_config_file` ensures the parent directory exists and returns the full
/// path under the (prefixed) config home. We only need the path; the side-effect
/// of creating the dir is harmless and exactly what [`save`] wants anyway.
pub fn config_path() -> Result<PathBuf> {
    let dirs = xdg::BaseDirectories::with_prefix("conjure");
    Ok(dirs.place_config_file("config.toml")?)
}

/// Load config from an explicit path. An absent file yields [`Config::default`]
/// (the zero-config invariant); a present-but-malformed file is a hard error so
/// a typo is loud rather than silently reverting to defaults.
pub fn load_from(path: &std::path::Path) -> Result<Config> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(toml::from_str(&text)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e.into()),
    }
}

/// Load config from the resolved XDG path.
pub fn load() -> Result<Config> {
    load_from(&config_path()?)
}

/// Write `cfg` to `path` as pretty TOML.
pub fn save_to(path: &std::path::Path, cfg: &Config) -> Result<()> {
    let text = toml::to_string_pretty(cfg)?;
    std::fs::write(path, text)?;
    Ok(())
}

/// Save config to the resolved XDG path.
pub fn save(cfg: &Config) -> Result<()> {
    save_to(&config_path()?, cfg)
}

/// Top-level user configuration. Every field has a `Default` that reproduces
/// v1's hard-coded values, so a missing file or any missing field falls back
/// to the shipped behavior (the zero-config invariant).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    pub hotkey: HotkeyConfig,
    pub storage: StorageConfig,
    pub advanced: AdvancedConfig,
}

/// Global-hotkey binding, as raw strings. The parse into
/// `tauri_plugin_global_shortcut::{Modifiers, Code}` happens in `app-tauri`
/// (keeps this crate platform-free).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    /// Any of: `super`, `shift`, `alt`, `control`.
    pub modifiers: Vec<String>,
    /// A `tauri_plugin_global_shortcut` `Code` name, e.g. `Space`, `KeyP`.
    pub key: String,
}

/// Prompt-library location.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct StorageConfig {
    /// Path to the prompt library; a leading `~/` is expanded by
    /// [`expand_tilde`]. Defaults to `~/.prompts`.
    pub prompts_path: String,
}

/// Hidden / advanced knobs — undocumented, ship-hidden per the roadmap.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AdvancedConfig {
    /// Focus-settle delay before synthetic Cmd+V, in milliseconds.
    /// Empirically tuned to 150ms (spike-validated); exposed only as an
    /// advanced override for machines that miss pastes.
    pub focus_settle_ms: u64,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            modifiers: vec!["super".into(), "shift".into()],
            key: "Space".into(),
        }
    }
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            prompts_path: "~/.prompts".into(),
        }
    }
}

impl Default for AdvancedConfig {
    fn default() -> Self {
        Self {
            focus_settle_ms: 150,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: HotkeyConfig::default(),
            storage: StorageConfig::default(),
            advanced: AdvancedConfig::default(),
        }
    }
}
