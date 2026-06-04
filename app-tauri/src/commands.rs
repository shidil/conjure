use std::sync::Mutex;

use prompt_store::FsPromptStore;
use search::{Search, SearchHit};
use serde::Serialize;
use tauri::Manager;

/// Deep-link that opens System Settings straight to the Accessibility pane.
/// The `x-apple.systempreferences:` scheme is the documented way to jump to a
/// specific privacy pane; a typo here would silently open nothing, so it's a
/// const guarded by a unit test rather than an inline string literal.
pub const ACCESSIBILITY_SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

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
}

impl AppState {
    pub fn new(store: FsPromptStore) -> Self {
        let prompts = store.list();
        Self {
            store,
            search: Mutex::new(Search::new(prompts)),
            stashed_pid: Mutex::new(None),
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

    // 3. Restore focus → paste. Both are skipped if there is no stashed pid.
    if let Some(pid) = pid {
        let restored = macos_shim::restore_focus(pid);
        if !restored {
            eprintln!("phase-5: restore_focus({pid}) returned false; skipping paste");
            return Ok(());
        }
        if let Err(e) = macos_shim::paste_text(&prompt.body) {
            eprintln!("phase-5: paste_text failed: {e}");
            return Ok(());
        }
    } else {
        eprintln!("phase-5: no stashed pid; nothing to paste into (likely cold-start or rapid re-show)");
        return Ok(());
    }

    // 4. Best-effort touch. Log on failure, never propagate.
    if let Err(e) = state.store.touch(&prompt.id) {
        eprintln!("phase-5: touch({}) failed: {e}", prompt.id);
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

/// Open System Settings at the Accessibility pane so the user can grant the
/// permission. Invoked from the onboarding window's "Open Settings" button.
#[tauri::command]
pub fn open_accessibility_settings() -> Result<(), String> {
    open::that(ACCESSIBILITY_SETTINGS_URL).map_err(|e| e.to_string())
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
        let dir = tempfile::tempdir().expect("create temp dir");
        let store = FsPromptStore::new(dir.path().to_path_buf()).expect("open store");
        let state = AppState::new(store);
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

    /// Guards against a typo in the Accessibility deep-link — a wrong scheme or
    /// pane id silently opens nothing rather than erroring, so the literal value
    /// is pinned here.
    #[test]
    fn accessibility_settings_url_is_the_privacy_pane_deeplink() {
        assert_eq!(
            ACCESSIBILITY_SETTINGS_URL,
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        );
    }
}
