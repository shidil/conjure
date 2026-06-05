//! Menu-bar tray icon for v1.1. Three items:
//!   - **Settings** — opens the settings webview (Phase G).
//!   - **Open library folder** — Finder-opens the resolved prompts root.
//!   - **Quit** — exits the app.
//!
//! The pure id->action mapping lives here (and is tested) so a typo in a
//! menu id can never silently misroute an event. The Tauri side (tray
//! builder + open spawn + window show) lives in `lib.rs::run`.

/// The discrete tray menu actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Settings,
    OpenLibrary,
    Quit,
}

impl TrayAction {
    /// Stable string id used by the Tauri menu items. Both the menu builder
    /// and the event handler MUST go through this so the wiring stays in
    /// sync (drift caught by the unit tests).
    pub fn id(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::OpenLibrary => "open-library",
            Self::Quit => "quit",
        }
    }
}

/// Reverse mapping: a menu event id -> action, or `None` for unknown ids.
pub fn tray_action_for(id: &str) -> Option<TrayAction> {
    match id {
        "settings" => Some(TrayAction::Settings),
        "open-library" => Some(TrayAction::OpenLibrary),
        "quit" => Some(TrayAction::Quit),
        _ => None,
    }
}
