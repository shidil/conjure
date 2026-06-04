//! Shared types for prompt-launcher v1 — `Prompt`, `Frontmatter`, and the v2
//! forward-compat action seam (`PromptAction` + `Context`).

mod action;
mod prompt;
pub use action::{Context, PromptAction};
pub use prompt::{Frontmatter, Prompt};
