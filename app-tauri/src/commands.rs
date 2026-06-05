use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Duration;

use prompt_store::FsPromptStore;
use search::{Search, SearchHit};
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_global_shortcut::Shortcut;

/// First N chars of a prompt body sent to the webview. Why a DTO: `Prompt` carries
/// a `PathBuf` (doesn't round-trip cleanly to JS) and the full body is wasted bytes
/// per keystroke. The webview only needs enough text for a one-line preview.
const PREVIEW_LEN: usize = 200;

/// Application state shared across Tauri commands. Built once in `setup` and
/// handed to commands via `tauri::State<'_, AppState>`.
pub struct AppState {
    /// Filesystem-backed prompt library. Kept around so `select_prompt` can
    /// re-`list()` to resolve an id and `touch` it after a paste.
    pub store: FsPromptStore,
    /// In-memory fuzzy index. Wrapped in a Mutex because `Search::query` takes
    /// `&self` but `Search::update` (hot-reload, Phase 5+) takes `&mut self`.
    pub search: Mutex<Search>,
    /// Pid of the app that was frontmost when the hotkey fired, stashed before
    /// the overlay shows (once it shows, *we* are frontmost and the pid is lost).
    /// Consumed by `select_prompt` to restore focus before pasting; cleared on
    /// Esc-dismiss so a stale pid never receives a paste.
    pub stashed_pid: Mutex<Option<i32>>,
    /// The active global hotkey, parsed once from config at startup. Both the
    /// plugin registration and the handler's equality check read this same
    /// value, so they cannot drift apart. Mutex so Phase G can swap it on
    /// live re-registration from the settings UI.
    pub shortcut: Mutex<Shortcut>,
    /// Focus-settle delay applied between focus restore and the synthetic
    /// Cmd+V. Sourced from `config.advanced.focus_settle_ms`; Mutex so
    /// Phase G can swap it from the settings UI without a relaunch.
    pub focus_settle: Mutex<Duration>,
    /// True while the Phase-F Accessibility-grant background poll is
    /// running. Lets `start_ax_poll` be idempotent — repeated show()s of
    /// the onboarding window don't stack timers.
    pub ax_polling: AtomicBool,
}

impl AppState {
    pub fn new(store: FsPromptStore, shortcut: Shortcut, focus_settle: Duration) -> Self {
        let prompts = store.list();
        Self {
            store,
            search: Mutex::new(Search::new(prompts)),
            stashed_pid: Mutex::new(None),
            shortcut: Mutex::new(shortcut),
            focus_settle: Mutex::new(focus_settle),
            ax_polling: AtomicBool::new(false),
        }
    }
}

/// Clear the stashed frontmost pid. Called on Esc-dismiss (`hide_overlay`) so a
/// subsequent hotkey-fire stashes a fresh pid rather than letting a later
/// `select_prompt` paste into a now-stale target. Idempotent; a poisoned lock is
/// treated as already-cleared.
pub fn clear_stashed_pid(state: &AppState) {
    if let Ok(mut slot) = state.stashed_pid.lock() {
        *slot = None;
    }
}

/// What the webview receives per hit. Mirrors the `SearchHit { prompt, score }`
/// shape but flattens the parts the UI actually renders, and clips the body
/// to a preview.
#[derive(Debug, Clone, Serialize)]
pub struct SearchHitDto {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub score: f64,
    pub preview: String,
}

impl From<SearchHit> for SearchHitDto {
    fn from(h: SearchHit) -> Self {
        Self {
            id: h.prompt.id,
            title: h.prompt.frontmatter.title,
            tags: h.prompt.frontmatter.tags,
            score: h.score,
            preview: preview_of(&h.prompt.body),
        }
    }
}

fn preview_of(body: &str) -> String {
    body.chars().take(PREVIEW_LEN).collect()
}

/// Pure function so the wiring is testable without a Tauri app context.
pub fn run_search(search: &Search, query: &str) -> Vec<SearchHitDto> {
    search
        .query(query)
        .into_iter()
        .map(SearchHitDto::from)
        .collect()
}

#[tauri::command]
pub async fn search(
    state: tauri::State<'_, AppState>,
    query: String,
) -> Result<Vec<SearchHitDto>, String> {
    let guard = state.search.lock().map_err(|e| e.to_string())?;
    Ok(run_search(&guard, &query))
}

#[tauri::command]
pub async fn select_prompt(
    state: tauri::State<'_, AppState>,
    app: tauri::AppHandle,
    id: String,
) -> Result<(), String> {
    let prompt = state.store.list().into_iter().find(|p| p.id == id);
    let Some(prompt) = prompt else {
        return Err(format!("no prompt with id {id}"));
    };

    // 1. Hide overlay first so focus return has a target. (Reversing this lets
    //    the overlay steal focus back from the target app — spike-verified order.)
    if let Some(win) = app.get_webview_window("overlay") {
        win.hide().map_err(|e| e.to_string())?;
    }

    // 2. Take the stashed pid (clears it so a missing-pid second invocation is a no-op).
    let pid = state.stashed_pid.lock().ok().and_then(|mut s| s.take());

    // No stashed pid → no focus target. Preserve the original observable behavior:
    // log and bail before any action runs (cold-start or rapid re-show).
    if pid.is_none() {
        eprintln!(
            "phase-8: no stashed pid; nothing to paste into (likely cold-start or rapid re-show)"
        );
        return Ok(());
    }

    // 3. Build the action Context and dispatch by `Frontmatter.kind` through the
    //    PromptAction trait seam. v1 has one concrete action (PasteAction); v2 slots
    //    AgentAction into this match WITHOUT touching the trait or this dispatch.
    let ctx = app_core::Context {
        prompt: &prompt,
        focused_app_pid: pid,
        focused_window_title: None, // v2: per-app routing
        selection_text: None,       // v2: {{selection}} variable
    };

    let focus_settle = state
        .focus_settle
        .lock()
        .map(|g| *g)
        .unwrap_or(Duration::from_millis(150));
    let action: Box<dyn app_core::PromptAction> = match prompt.frontmatter.kind.as_str() {
        "paste" => Box::new(crate::action::PasteAction { focus_settle }),
        // Unknown / future kinds (incl. v2's reserved "agent"): v1 falls back to
        // paste but warns. v2 replaces this arm with a real AgentAction dispatch.
        other => {
            eprintln!("phase-8: unknown kind '{other}', falling back to paste");
            Box::new(crate::action::PasteAction { focus_settle })
        }
    };

    // The action either pasted (Ok) or skipped (Err — an expected miss like
    // focus-not-landed, or a real paste failure). Either way we log and continue;
    // a failed/skipped paste must never crash the app, so we never `?`-propagate.
    // We don't say "failed" here because the most common Err is the *expected*
    // restore-focus miss, not a fault — the message itself carries the detail.
    if let Err(e) = action.execute(&ctx) {
        eprintln!("phase-8: paste skipped: {e}");
        return Ok(());
    }

    // 4. Best-effort touch — only after a successful execute, so last_used reflects
    //    a prompt that was actually used. Log on failure, never propagate.
    if let Err(e) = state.store.touch(&prompt.id) {
        eprintln!("phase-8: touch({}) failed: {e}", prompt.id);
    }

    Ok(())
}

#[tauri::command]
pub fn hide_overlay(
    state: tauri::State<'_, AppState>,
    window: tauri::Window,
) -> Result<(), String> {
    // Esc-style dismissal: clear stashed pid so a subsequent hotkey-fire stashes fresh.
    clear_stashed_pid(&state);
    window.hide().map_err(|e| e.to_string())
}

/// Trigger the native macOS Accessibility permission prompt. Invoked from the
/// onboarding window's "Open Settings" button. This does two things a plain
/// deep-link can't:
///   1. Registers this app into System Settings ▸ Privacy & Security ▸
///      Accessibility so there's actually a toggle for the user to flip.
///   2. Shows the native system dialog whose "Open System Settings" button jumps
///      straight to that pane AND dismisses the dialog when clicked.
///
/// We deliberately do NOT also open a deep-link: the native dialog is the single
/// settings-opener, so it can't be left orphaned behind a separately-opened
/// Settings window (the Phase 6 smoke symptom). Returns the current grant state
/// (false until the user enables it). No-op returning true on non-macOS.
#[tauri::command]
pub fn request_accessibility() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos_shim::prompt_accessibility_grant()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Read the on-disk config and return it (JSON-encoded to the webview).
/// A missing file yields v1 defaults — preserves the zero-config invariant
/// (see config crate). Parse errors surface as a string for the UI.
#[tauri::command]
pub fn get_config() -> Result<config::Config, String> {
    config::load().map_err(|e| format!("{e}"))
}

/// Persist a `Config` from the settings webview, then apply what can be
/// applied live (hotkey re-registration, focus-settle delay) and report
/// whether anything requires a restart (storage path change — the prompt
/// store is built once at launch).
///
/// On any failure, the on-disk file is the source of truth — a save error
/// is returned and the in-memory state is left untouched.
#[tauri::command]
pub fn set_config(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    cfg: config::Config,
) -> Result<SetConfigResult, String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    let old_storage = {
        // Snapshot the old storage path for the restart-required check
        // before we touch anything else.
        config::load().unwrap_or_default().storage.prompts_path
    };

    config::save(&cfg).map_err(|e| format!("save failed: {e}"))?;

    // Apply focus-settle live.
    if let Ok(mut slot) = state.focus_settle.lock() {
        *slot = Duration::from_millis(cfg.advanced.focus_settle_ms);
    }

    // Try live hotkey re-register. If anything fails we fall back to
    // "restart to apply" — the save itself already landed.
    let new_shortcut = crate::parse_hotkey(&cfg.hotkey);
    let mut hotkey_restart_required = false;
    let old_shortcut = state.shortcut.lock().ok().map(|g| *g);
    let gs = app.global_shortcut();
    if let Some(old) = old_shortcut {
        if old != new_shortcut {
            let unreg = gs.unregister(old);
            let reg = gs.register(new_shortcut);
            if unreg.is_err() || reg.is_err() {
                hotkey_restart_required = true;
            }
            if let Ok(mut slot) = state.shortcut.lock() {
                *slot = new_shortcut;
            }
        }
    }

    let storage_restart_required = old_storage != cfg.storage.prompts_path;

    Ok(SetConfigResult {
        restart_required: hotkey_restart_required || storage_restart_required,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct SetConfigResult {
    pub restart_required: bool,
}

/// Re-read the live Accessibility grant. The onboarding window calls this from
/// its "I've enabled it" button. When granted, this hides the onboarding window
/// itself (Rust-side, mirroring `hide_overlay`) and returns `true` — the JS side
/// deliberately does NOT call a window API, because `window.hide()` from the
/// webview is a capability-gated core command and this app routes all window
/// ops through Rust commands instead of shipping a `capabilities/` set. On
/// non-macOS there's no such grant, so we report `true` (onboarding is
/// macOS-only anyway).
#[tauri::command]
pub fn recheck_accessibility(window: tauri::Window) -> bool {
    #[cfg(target_os = "macos")]
    let granted = macos_shim::is_accessibility_granted();
    #[cfg(not(target_os = "macos"))]
    let granted = true;

    if granted {
        // Dismiss the onboarding dialog; the overlay stays hidden until the hotkey.
        let _ = window.hide();
    }
    granted
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_core::{Frontmatter, Prompt};
    use chrono::{Duration, Utc};
    use std::path::PathBuf;

    fn make_prompt(id: &str, title: &str, body: &str, hours_ago: Option<i64>) -> Prompt {
        Prompt {
            id: id.into(),
            path: PathBuf::from(format!("{id}.md")),
            frontmatter: Frontmatter {
                title: title.into(),
                tags: vec!["t1".into()],
                last_used: hours_ago.map(|h| Utc::now() - Duration::hours(h)),
                kind: "paste".into(),
            },
            body: body.into(),
        }
    }

    #[test]
    fn dto_carries_id_title_tags_score_preview() {
        let prompts = vec![make_prompt("a", "alpha", "body of alpha", None)];
        let search = Search::new(prompts);
        let hits = run_search(&search, "alpha");
        assert_eq!(hits.len(), 1);
        let h = &hits[0];
        assert_eq!(h.id, "a");
        assert_eq!(h.title, "alpha");
        assert_eq!(h.tags, vec!["t1".to_string()]);
        assert!(h.score > 0.0, "score should be positive on a match");
        assert!(h.preview.contains("body of alpha"));
    }

    #[test]
    fn scores_sort_descending() {
        let prompts = vec![
            make_prompt("a", "code review", "body about code review", None),
            make_prompt("b", "writing tips", "unrelated text", None),
            make_prompt("c", "code", "body", None),
        ];
        let search = Search::new(prompts);
        let hits = run_search(&search, "code review");
        assert_eq!(hits[0].id, "a", "exact title match should top the list");
        for w in hits.windows(2) {
            assert!(
                w[0].score >= w[1].score,
                "scores not monotonic: {} then {}",
                w[0].score,
                w[1].score
            );
        }
    }

    #[test]
    fn empty_query_returns_all_in_recency_order() {
        let prompts = vec![
            make_prompt("old", "old", "x", Some(48)),
            make_prompt("new", "new", "x", Some(1)),
            make_prompt("never", "never", "x", None),
        ];
        let search = Search::new(prompts);
        let hits = run_search(&search, "");
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0].id, "new", "most recent first");
        assert_eq!(hits[1].id, "old");
        assert_eq!(hits[2].id, "never", "never-used sorts last");
    }

    #[test]
    fn preview_caps_at_200_chars() {
        let big = "x".repeat(500);
        let prompts = vec![make_prompt("a", "alpha", &big, None)];
        let search = Search::new(prompts);
        let hits = run_search(&search, "alpha");
        assert_eq!(hits[0].preview.chars().count(), PREVIEW_LEN);
    }

    #[test]
    fn preview_handles_short_body() {
        let prompts = vec![make_prompt("a", "alpha", "tiny", None)];
        let search = Search::new(prompts);
        let hits = run_search(&search, "alpha");
        assert_eq!(hits[0].preview, "tiny");
    }

    /// Build an `AppState` over an empty temp store with the stashed pid preset.
    /// The temp dir is gone once this returns, which is fine: the pid tests only
    /// exercise the `stashed_pid` slot, never `list`/`touch`.
    fn state_with_pid(pid: Option<i32>) -> AppState {
        use tauri_plugin_global_shortcut::{Code, Modifiers};
        let dir = tempfile::tempdir().expect("create temp dir");
        let store = FsPromptStore::new(dir.path().to_path_buf()).expect("open store");
        let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::Space);
        // Disambiguate: the test module imports chrono::Duration above; we want
        // the std one to match AppState::new's signature.
        let state = AppState::new(store, shortcut, std::time::Duration::from_millis(150));
        *state.stashed_pid.lock().unwrap() = pid;
        state
    }

    /// Mirrors `select_prompt` step 2: taking the stashed pid yields it once and
    /// leaves the slot empty, so a second invocation finds nothing to paste into.
    #[test]
    fn taking_stashed_pid_consumes_it() {
        let state = state_with_pid(Some(4242));
        let taken = state.stashed_pid.lock().unwrap().take();
        assert_eq!(taken, Some(4242), "first take returns the stashed pid");
        assert_eq!(
            *state.stashed_pid.lock().unwrap(),
            None,
            "slot is cleared after take, so a re-select is a no-op"
        );
    }

    /// The no-stash branch: with no pid stashed (cold start / rapid re-show),
    /// taking yields `None` and `select_prompt` bails before any paste.
    #[test]
    fn no_stashed_pid_take_yields_none() {
        let state = state_with_pid(None);
        let taken = state.stashed_pid.lock().unwrap().take();
        assert_eq!(taken, None);
    }

    /// `hide_overlay`'s Esc-safe step: clearing the stash leaves the slot empty so
    /// an Esc → hotkey-again → select sequence can't paste into a stale pid.
    #[test]
    fn clear_stashed_pid_empties_a_set_slot() {
        let state = state_with_pid(Some(777));
        clear_stashed_pid(&state);
        assert_eq!(*state.stashed_pid.lock().unwrap(), None);
    }
}
