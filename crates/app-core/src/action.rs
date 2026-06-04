//! The v2 forward-compat seam: a pure `PromptAction` trait + runtime `Context`.
//!
//! v1 ships exactly one concrete impl — `PasteAction`, which lives in `app-tauri`
//! because pasting is a macOS-effectful operation and `app-core` is a pure types
//! crate (it must never depend on `macos-shim`). v2 (Smithers-style `AgentAction`)
//! slots a new impl in *additively*: it implements this same trait and is selected
//! by `Frontmatter.kind` in the existing `select_prompt` dispatch, without touching
//! either this trait or the dispatch shape. That additivity is the whole point of
//! the seam (docs/plans/v1.md §60-62, §953, §959).

use crate::Prompt;

/// Runtime context handed to a [`PromptAction`] when the user selects a prompt.
///
/// v1 fills `prompt` + `focused_app_pid`. `focused_window_title` and
/// `selection_text` are reserved for v2 and are always `None` in v1:
///   - `focused_window_title` — v2 per-app routing reads the title to pick the
///     right prompt/action for the focused application.
///   - `selection_text` — v2 `{{selection}}` variable expansion reads the current
///     selection to substitute into the prompt body.
///
/// `Context` *borrows* the `Prompt` (via a lifetime) rather than cloning it: the
/// action only needs read access to the body/frontmatter for the duration of the
/// call, so a borrow avoids a clone of the full prompt (path + body) on every
/// selection. The borrow is short-lived (it lives only across `execute`), so it
/// imposes no awkwardness on the Tauri call site, which already owns the `Prompt`.
pub struct Context<'a> {
    pub prompt: &'a Prompt,
    pub focused_app_pid: Option<i32>,
    /// Reserved for v2 per-app routing. Always `None` in v1.
    pub focused_window_title: Option<String>,
    /// Reserved for v2 `{{selection}}` variable expansion. Always `None` in v1.
    pub selection_text: Option<String>,
}

/// A thing that can be performed when the user selects a prompt.
///
/// v1 ships exactly one impl (`PasteAction`, in `app-tauri`). v2 adds
/// `AgentAction` (Smithers) **without** touching this trait or the
/// `select_prompt` dispatch — that additivity is the whole point of the seam.
/// Dispatch is keyed on [`crate::Frontmatter::kind`].
pub trait PromptAction {
    /// Perform the action. Errors propagate to the caller, which logs and
    /// continues (a failed paste must never crash the app).
    fn execute(&self, ctx: &Context<'_>) -> anyhow::Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Frontmatter, Prompt};
    use std::cell::RefCell;
    use std::path::PathBuf;

    fn sample_prompt() -> Prompt {
        Prompt {
            id: "seam-demo".into(),
            path: PathBuf::from("seam-demo.md"),
            frontmatter: Frontmatter {
                title: "Seam Demo".into(),
                tags: vec!["seam".into()],
                last_used: None,
                kind: "paste".into(),
            },
            body: "the body".into(),
        }
    }

    /// A tiny in-crate stub impl proving the trait is callable through a
    /// `&dyn PromptAction` trait object and that `Context` carries its fields.
    /// Records the (body, pid) it was handed so the test can assert on them.
    struct RecordingAction {
        seen: RefCell<Vec<(String, Option<i32>)>>,
    }

    impl PromptAction for RecordingAction {
        fn execute(&self, ctx: &Context<'_>) -> anyhow::Result<()> {
            self.seen
                .borrow_mut()
                .push((ctx.prompt.body.clone(), ctx.focused_app_pid));
            Ok(())
        }
    }

    #[test]
    fn trait_object_is_callable_and_context_carries_fields() {
        let prompt = sample_prompt();
        let ctx = Context {
            prompt: &prompt,
            focused_app_pid: Some(4242),
            focused_window_title: None,
            selection_text: None,
        };

        let action = RecordingAction {
            seen: RefCell::new(Vec::new()),
        };
        // Exercise via a trait object to prove dispatch through `&dyn PromptAction`.
        let dynamic: &dyn PromptAction = &action;
        dynamic
            .execute(&ctx)
            .expect("recording action is infallible");

        let seen = action.seen.borrow();
        assert_eq!(seen.len(), 1, "execute ran exactly once");
        assert_eq!(seen[0].0, "the body", "Context carried the prompt body");
        assert_eq!(seen[0].1, Some(4242), "Context carried the focused pid");
    }

    #[test]
    fn context_v2_fields_default_to_none_in_v1() {
        let prompt = sample_prompt();
        let ctx = Context {
            prompt: &prompt,
            focused_app_pid: None,
            focused_window_title: None,
            selection_text: None,
        };
        assert!(
            ctx.focused_window_title.is_none(),
            "v2 routing field is None in v1"
        );
        assert!(
            ctx.selection_text.is_none(),
            "v2 selection field is None in v1"
        );
        assert!(ctx.focused_app_pid.is_none());
    }

    /// A fallible stub proving the `anyhow::Result` error path is wired so callers
    /// can log-and-continue (mirrors how `select_prompt` handles a failed paste).
    #[test]
    fn errors_propagate_through_the_trait() {
        struct FailingAction;
        impl PromptAction for FailingAction {
            fn execute(&self, _ctx: &Context<'_>) -> anyhow::Result<()> {
                anyhow::bail!("simulated paste failure")
            }
        }
        let prompt = sample_prompt();
        let ctx = Context {
            prompt: &prompt,
            focused_app_pid: Some(1),
            focused_window_title: None,
            selection_text: None,
        };
        let err = FailingAction.execute(&ctx).unwrap_err();
        assert!(err.to_string().contains("simulated paste failure"));
    }
}
