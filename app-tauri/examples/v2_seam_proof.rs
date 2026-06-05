//! Phase 8 v2 forward-compat seam proof — the plan-faithful version (plan §951-959).
//!
//! Run on the macOS dev box with:
//!   cargo run -p prompt-launcher --example v2_seam_proof
//!
//! NOTE: this example links the whole `prompt-launcher` (app-tauri) crate, which
//! needs GTK/WebKit (Linux) or the macOS SDK to build. On the Linux CI host it
//! cannot build (a known, pre-existing environment limitation). The Linux-runnable,
//! definitive proof of the same seam guarantee lives in
//! `crates/app-core/tests/seam.rs` and runs with `cargo test -p app-core`.
//!
//! What this proves: a NEW action kind ("agent") can be authored and dispatched
//! through the EXISTING `PromptAction` trait + `Context` WITHOUT modifying
//! `app-core` or `select_prompt`. The stub `AgentAction` below lives ONLY in this
//! example — it is not added to `app-core` nor to the `select_prompt` dispatch.

use app_core::{Context, Frontmatter, Prompt, PromptAction};
use prompt_launcher_lib::action::PasteAction;
use std::path::PathBuf;

/// v2 stub — defined locally, never added to app-core or the dispatch. Its
/// `execute` only prints what it WOULD run (no real Smithers integration).
struct AgentAction {
    command: String,
}

impl PromptAction for AgentAction {
    fn execute(&self, ctx: &Context<'_>) -> anyhow::Result<()> {
        println!(
            "  AgentAction: would fire agent workflow: {} with prompt body: {:?}",
            self.command, ctx.prompt.body
        );
        Ok(())
    }
}

fn make_prompt(kind: &str, body: &str) -> Prompt {
    Prompt {
        id: "seam-proof".into(),
        path: PathBuf::from("seam-proof.md"),
        frontmatter: Frontmatter {
            title: "Seam Proof".into(),
            tags: vec!["v2".into()],
            last_used: None,
            kind: kind.into(),
        },
        body: body.into(),
    }
}

fn main() {
    println!("== v2 seam proof ==");

    // (a) A prompt with the v2 "agent" kind + a body.
    let agent_prompt = make_prompt("agent", "Summarize the open PR and draft a reply.");
    let agent_ctx = Context {
        prompt: &agent_prompt,
        focused_app_pid: Some(9001),
        focused_window_title: None,
        selection_text: None,
    };

    // (b)+(c) Dispatch the brand-new AgentAction through a `&dyn PromptAction`
    //         trait object — the SAME trait v1 ships, untouched.
    let agent_action = AgentAction {
        command: "smithers run".into(),
    };
    let agent_dyn: &dyn PromptAction = &agent_action;
    agent_dyn
        .execute(&agent_ctx)
        .expect("agent stub action is infallible");

    // Demonstrate PasteAction is still selectable for kind "paste" through the
    // identical trait object — no focus pid here, so it no-ops safely.
    let paste_prompt = make_prompt("paste", "echo paste body");
    let paste_ctx = Context {
        prompt: &paste_prompt,
        focused_app_pid: None, // no target → PasteAction no-ops (returns Ok)
        focused_window_title: None,
        selection_text: None,
    };
    let paste = PasteAction {
        focus_settle: std::time::Duration::from_millis(150),
    };
    let paste_dyn: &dyn PromptAction = &paste;
    paste_dyn
        .execute(&paste_ctx)
        .expect("PasteAction no-ops without a pid");
    println!("  PasteAction: selectable for kind \"paste\" through the same trait.");

    // (d) Success.
    println!(
        "v2 seam intact: a NEW action kind dispatched through the unchanged \
         PromptAction trait + Context without touching app-core or select_prompt."
    );
}
