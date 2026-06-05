use config::{Config, HotkeyConfig};
use prompt_store::FsPromptStore;
use std::str::FromStr;
use std::time::Duration;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{ActivationPolicy, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

use crate::tray::{tray_action_for, TrayAction};

pub mod action;
pub mod ax_poll;
pub mod bootstrap;
pub mod commands;
pub mod tray;

use commands::AppState;

/// The v1 default global hotkey — `Cmd+Shift+Space`. Returned by `parse_hotkey`
/// on any unrecognized token so a TOML typo can never brick the launcher.
fn default_hotkey() -> Shortcut {
    Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::Space)
}

/// Resolve the prompt library root from config (tilde-expanded).
pub fn resolve_prompts_root(cfg: &Config) -> std::path::PathBuf {
    config::expand_tilde(&cfg.storage.prompts_path)
}

fn modifier_from_str(tok: &str) -> Option<Modifiers> {
    match tok.to_ascii_lowercase().as_str() {
        "super" | "cmd" | "command" => Some(Modifiers::SUPER),
        "shift" => Some(Modifiers::SHIFT),
        "alt" | "option" => Some(Modifiers::ALT),
        "control" | "ctrl" => Some(Modifiers::CONTROL),
        _ => None,
    }
}

/// Parse a `HotkeyConfig` (strings) into a `Shortcut`. Any unrecognized
/// modifier or key, or an empty modifier list, falls back to the v1 default
/// (`Cmd+Shift+Space`) so a TOML typo never bricks the launcher.
pub fn parse_hotkey(hk: &HotkeyConfig) -> Shortcut {
    if hk.modifiers.is_empty() {
        return default_hotkey();
    }
    let mut mods = Modifiers::empty();
    for m in &hk.modifiers {
        match modifier_from_str(m) {
            Some(bit) => mods |= bit,
            None => return default_hotkey(),
        }
    }
    let code = match Code::from_str(&hk.key) {
        Ok(c) => c,
        Err(_) => return default_hotkey(),
    };
    Shortcut::new(Some(mods), code)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load config once at startup so the hotkey, storage path, and (Phase D)
    // focus-settle all see the same values. Missing or partial config falls
    // back to v1 defaults — the zero-config invariant.
    let cfg = config::load().unwrap_or_default();
    let shortcut = parse_hotkey(&cfg.hotkey);
    let focus_settle = Duration::from_millis(cfg.advanced.focus_settle_ms);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_shortcut(shortcut)
                .unwrap()
                .with_handler(move |app, sc, event| {
                    // Source of truth for the active shortcut is AppState so
                    // Phase G's live re-register (set_config) actually fires
                    // the handler against the NEW key. The startup-captured
                    // `shortcut` is only the initial registration value.
                    let current = app
                        .try_state::<AppState>()
                        .and_then(|s| s.shortcut.lock().ok().map(|g| *g))
                        .unwrap_or(shortcut);
                    if sc == &current && event.state == ShortcutState::Pressed {
                        // Block usage until Accessibility is granted (docs/plans/v1.md):
                        // without the grant, synthetic Cmd+V is silently dropped, so
                        // summoning the overlay is a dead-end. Re-surface the onboarding
                        // window instead so the press isn't an unexplained no-op. The
                        // check is live, so the hotkey starts working the moment the
                        // user grants the permission.
                        #[cfg(target_os = "macos")]
                        if !macos_shim::is_accessibility_granted() {
                            if let Some(win) = app.get_webview_window("onboarding") {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                            // Re-arm the auto-poll so the window self-dismisses
                            // the moment the user grants the permission — even
                            // if it had stopped after a previous Esc-dismiss.
                            ax_poll::start_ax_poll(app.clone());
                            return;
                        }
                        // Stash the frontmost pid BEFORE showing the overlay — once we
                        // show, our process is frontmost and the prior app's pid is gone.
                        // Failure to capture is a no-op (select_prompt's no-pid branch).
                        if let Some(pid) = macos_shim::capture_frontmost_pid() {
                            if let Some(state) = app.try_state::<AppState>() {
                                if let Ok(mut slot) = state.stashed_pid.lock() {
                                    *slot = Some(pid);
                                }
                            }
                        }
                        if let Some(win) = app.get_webview_window("overlay") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::search,
            commands::select_prompt,
            commands::hide_overlay,
            commands::request_accessibility,
            commands::recheck_accessibility,
            commands::get_config,
            commands::set_config,
        ])
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(ActivationPolicy::Accessory);

            // First-run onboarding: without the Accessibility grant our synthetic
            // Cmd+V is silently dropped, so paste would fail invisibly. Surface a
            // one-time dialog to walk the user through enabling it. Skip entirely
            // when already granted — the overlay stays hidden until the hotkey.
            #[cfg(target_os = "macos")]
            {
                if !macos_shim::is_accessibility_granted() {
                    // Show the explanation window only. The native permission
                    // prompt (which registers the app + opens Settings) fires
                    // from the window's "Open Settings" button via
                    // `request_accessibility`, so the system dialog appears once,
                    // is the sole path to Settings, and self-dismisses when used
                    // — no orphaned dialog (Phase 6 smoke finding).
                    if let Some(win) = app.get_webview_window("onboarding") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                    // Phase F: spawn a 1Hz background poll that closes the
                    // onboarding window the moment the grant lands. The webview
                    // button still works as a fallback (see commands.rs).
                    ax_poll::start_ax_poll(app.handle().clone());
                }
            }

            let root = resolve_prompts_root(&cfg);
            let store = FsPromptStore::new(root.clone())?;
            // First-run seed: drop the bundled examples in when the library is
            // empty so day one isn't a blank launcher. Best-effort — a write
            // error is logged but must not abort launch.
            if let Err(e) = bootstrap::bootstrap_examples_if_empty(&store) {
                eprintln!("phase-6: bootstrap_examples_if_empty failed: {e}");
            }
            app.manage(AppState::new(store, shortcut, focus_settle));

            // Menu-bar tray: Settings / Open library folder / Quit. Stable ids
            // come from `TrayAction::id()` so the menu side and the event side
            // can't drift (see `src/tray.rs` + `tests/tray.rs`).
            let settings_item =
                MenuItemBuilder::with_id(TrayAction::Settings.id(), "Settings…").build(app)?;
            let open_lib_item =
                MenuItemBuilder::with_id(TrayAction::OpenLibrary.id(), "Open library folder")
                    .build(app)?;
            let quit_item = MenuItemBuilder::with_id(TrayAction::Quit.id(), "Quit Conjure")
                .accelerator("CmdOrCtrl+Q")
                .build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&settings_item, &open_lib_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Conjure")
                .on_menu_event(move |app, event| {
                    let Some(action) = tray_action_for(event.id().as_ref()) else {
                        return;
                    };
                    match action {
                        TrayAction::Settings => {
                            // Phase G adds a real "settings" window; until then
                            // this is a no-op stub — log so the wiring is visible.
                            if let Some(win) = app.get_webview_window("settings") {
                                let _ = win.show();
                                let _ = win.set_focus();
                            } else {
                                eprintln!(
                                    "phase-v1.1: settings window not yet implemented (Phase G)"
                                );
                            }
                        }
                        TrayAction::OpenLibrary => {
                            #[cfg(target_os = "macos")]
                            {
                                if let Err(e) =
                                    std::process::Command::new("open").arg(&root).spawn()
                                {
                                    eprintln!("phase-v1.1: open library failed: {e}");
                                }
                            }
                        }
                        TrayAction::Quit => app.exit(0),
                    }
                });
            // Use the app's bundled icon for the tray; menubar shows it as a
            // template image so dark/light modes both render legibly.
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone()).icon_as_template(true);
            }
            tray_builder.build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
