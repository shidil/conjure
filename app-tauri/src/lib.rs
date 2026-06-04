use directories::UserDirs;
use prompt_store::FsPromptStore;
use tauri::{ActivationPolicy, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

pub mod bootstrap;
pub mod commands;

use commands::AppState;

fn hotkey() -> Shortcut {
    Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::Space)
}

fn prompts_root() -> Result<std::path::PathBuf, String> {
    let user_dirs = UserDirs::new().ok_or_else(|| "no home directory".to_string())?;
    Ok(user_dirs.home_dir().join(".prompts"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_shortcut(hotkey())
                .unwrap()
                .with_handler(|app, shortcut, event| {
                    if shortcut == &hotkey() && event.state == ShortcutState::Pressed {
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
            commands::open_accessibility_settings,
            commands::recheck_accessibility,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(ActivationPolicy::Accessory);

            // First-run onboarding: without the Accessibility grant our synthetic
            // Cmd+V is silently dropped, so paste would fail invisibly. Surface a
            // one-time dialog to walk the user through enabling it. Skip entirely
            // when already granted — the overlay stays hidden until the hotkey.
            #[cfg(target_os = "macos")]
            {
                if !macos_shim::is_accessibility_granted() {
                    // Trigger the native prompt AND register this app into the
                    // Accessibility list — without this the "Open Settings"
                    // deep-link lands on a pane with no toggle for us (Phase 6
                    // smoke finding). Returns the current (false) state; we just
                    // need the registration side effect here.
                    let _ = macos_shim::prompt_accessibility_grant();
                    if let Some(win) = app.get_webview_window("onboarding") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
            }

            let root = prompts_root()?;
            let store = FsPromptStore::new(root)?;
            // First-run seed: drop the bundled examples in when the library is
            // empty so day one isn't a blank launcher. Best-effort — a write
            // error is logged but must not abort launch.
            if let Err(e) = bootstrap::bootstrap_examples_if_empty(&store) {
                eprintln!("phase-6: bootstrap_examples_if_empty failed: {e}");
            }
            app.manage(AppState::new(store));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
