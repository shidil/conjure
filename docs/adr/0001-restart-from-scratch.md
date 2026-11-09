# 0001: Restart Conjure from scratch as an AI workflow launcher

- **Status:** accepted
- **Date:** 2026-11-10
- **Decided by:** owner

## Context
v1 (hotkey, fuzzy search, paste a saved prompt) shipped as v1.0.0 on 2026-06-04 and then sat unused for five months, including by its author: "prompts alone have lost their use." Prompts moved into the agents themselves (skills, slash commands, MCP prompts), and hotkey-paste is a commodity: six or more indie Mac apps do exactly that (`docs/research/2026-11-landscape.md`).

The owner wants a launcher for AI workflows: spot repeated tasks and make them convenient, delegate quickly to other agents, start workflows, search documents by meaning. The differentiators are AI depth (not generic chat, not one-shot prompts), speed, a native feel, and adaptiveness. v1 was built with older Claude Code versions and less capable models, without the AI-first SDLC and AI testing practice used since (see 0004).

A review of v1's code (2026-11-09) also found that the advertised hot reload was never wired up, that `touch` dropped unknown frontmatter keys, and that the v2 extension points were too thin for asynchronous agent work.

## Options considered
1. **Evolve v1 in place.** It keeps a tested paste path and Tauri shell. But the action model (`PromptAction::execute`, synchronous and returning `()`), context capture (pid only), and the UI stack (Tauri, which the owner no longer wants) all have to change. Little of the 1,000 lines of non-test Rust survives.
2. **Restart in a new repo.** It gives a clean history, but loses the repo, its issues and its continuity.
3. **Restart in this repo** (chosen). Tag v1 as `v1-tauri`, clear the code on a `restart` branch, rebuild from planning artefacts.

## Decision
Option 3. v1's code is archived at tag `v1-tauri` and is not a starting point. Its macOS findings carry over as written rules in `AGENTS.md`. The product is now defined by `PLAN.md`.

## Consequences
- Easier: one coherent design for asynchronous agent work, context capture and an inbox; the process (0004) applies from day one.
- Harder: the paste path and Accessibility onboarding must be rebuilt and re-proven on the new stack.
- Reversal: `git checkout v1-tauri` restores v1 in full.

## Revisit when
Not expected. If the delegation spike's go/no-go fails (Foundations) or the Q1 usage gate fails, the next step is to stop and rethink, not to return to v1.

## Sources
- Landscape evidence: `docs/research/2026-11-landscape.md` (2026-11-09).
- The owner's working review doc: https://claude.ai/artifact/YXy9ZD2EwQbgqjkDn3oC5a (2026-11-09/10), outside the repo.
