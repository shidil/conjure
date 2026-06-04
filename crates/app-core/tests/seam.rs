//! Phase 8 v2 forward-compat seam proof — the Linux-runnable, definitive version.
//!
//! This is the pure half of the proof (the app-tauri `examples/v2_seam_proof.rs`
//! is the plan-faithful half that runs on the macOS dev box). It proves the seam
//! guarantee directly against `app-core`: a *new* action kind can be authored and
//! dispatched through the existing `PromptAction` trait + `Context` WITHOUT
//! modifying `app-core` or `select_prompt`.
//!
//! Runs on Linux because it touches only `app-core`'s pure trait — no macOS, no
//! GUI. `cargo test -p app-core` exercises it.

use app_core::{Context, Frontmatter, Prompt, PromptAction};
use std::cell::RefCell;
use std::path::PathBuf;

/// A stub for the v2 "agent" action kind (Smithers-style). It is defined HERE in
/// the test, NOT in `app-core` and NOT in the `select_prompt` dispatch — exactly
/// how v2 would author a new action. Its `execute` just records what it would run.
struct AgentAction {
    command: String,
    fired: RefCell<Vec<String>>,
}

impl PromptAction for AgentAction {
    fn execute(&self, ctx: &Context<'_>) -> anyhow::Result<()> {
        self.fired.borrow_mut().push(format!(
            "would fire agent workflow: {} with prompt body: {}",
            self.command, ctx.prompt.body
        ));
        Ok(())
    }
}

fn make_prompt(kind: &str, body: &str) -> Prompt {
    Prompt {
        id: "agent-demo".into(),
        path: PathBuf::from("agent-demo.md"),
        frontmatter: Frontmatter {
            title: "Agent Demo".into(),
            tags: vec!["v2".into()],
            last_used: None,
            kind: kind.into(),
        },
        body: body.into(),
    }
}

/// The seam guarantee: a brand-new `AgentAction` (kind="agent") dispatches through
/// the unchanged `PromptAction` trait + `Context` via a `&dyn PromptAction` trait
/// object. If this compiles and passes, v2 is additive — no rewrite of the v1 trait
/// or the dispatch shape was needed.
#[test]
fn new_agent_action_dispatches_through_the_unchanged_trait() {
    let prompt = make_prompt("agent", "Summarize the open PR and draft a reply.");
    let ctx = Context {
        prompt: &prompt,
        focused_app_pid: Some(9001),
        focused_window_title: None,
        selection_text: None,
    };

    let agent = AgentAction {
        command: "smithers run".into(),
        fired: RefCell::new(Vec::new()),
    };

    // Dispatch through a trait object, mirroring select_prompt's
    // `Box<dyn PromptAction>` match arm — but with a kind app-core never heard of.
    let action: &dyn PromptAction = &agent;
    action
        .execute(&ctx)
        .expect("agent stub action is infallible");

    let fired = agent.fired.borrow();
    assert_eq!(fired.len(), 1, "the agent action ran exactly once");
    assert!(
        fired[0].contains("smithers run") && fired[0].contains("Summarize the open PR"),
        "the agent action saw its command and the prompt body via Context: {}",
        fired[0]
    );
}

/// Proves the same dispatch SHAPE used by select_prompt — `match kind` selecting a
/// `Box<dyn PromptAction>` — accommodates a v2 kind without app-core changes. We
/// model select_prompt's match locally (we can't import the app-tauri PasteAction
/// here — it's macOS-effectful — so the "paste" arm uses an inert local stub; the
/// POINT is that adding the "agent" arm required zero app-core edits).
#[test]
fn kind_based_dispatch_shape_accommodates_a_new_kind() {
    struct InertPaste;
    impl PromptAction for InertPaste {
        fn execute(&self, _ctx: &Context<'_>) -> anyhow::Result<()> {
            Ok(())
        }
    }

    fn select_action(kind: &str) -> Box<dyn PromptAction> {
        match kind {
            "paste" => Box::new(InertPaste),
            // v2 slots its real AgentAction here; app-core is untouched.
            "agent" => Box::new(AgentAction {
                command: "smithers run".into(),
                fired: RefCell::new(Vec::new()),
            }),
            _ => Box::new(InertPaste),
        }
    }

    for kind in ["paste", "agent", "something-future"] {
        let prompt = make_prompt(kind, "body");
        let ctx = Context {
            prompt: &prompt,
            focused_app_pid: Some(1),
            focused_window_title: None,
            selection_text: None,
        };
        select_action(kind)
            .execute(&ctx)
            .expect("every dispatched action is callable through the trait");
    }
}
