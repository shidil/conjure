# 0003: Delegate to the agent CLIs the user already has installed

- **Status:** proposed
- **Date:** 2026-11-10
- **Decided by:** owner, after the delegation spike (`docs/briefs/delegation-spike.md`)

## Context
Conjure hands tasks to agents and brings results back. It could call model APIs itself, or drive the agents the user already uses. The 2026-11-09 landscape scan found that Tinycast and Floe already use installed agent CLIs as their AI engine, but for chat only (`docs/research/2026-11-landscape.md`). No launcher supervises background runs across vendors with one inbox.

## Options considered
1. **Call model APIs directly.** Full control. But it means managing API keys, rebuilding tools, permissions and repo awareness, and owning an agent loop, which is a non-goal (`PLAN.md` §3).
2. **Drive installed CLIs headless** (`claude -p`, `codex exec`). They reuse the user's sign-in, tools, skills and repo context. But the CLIs change their flags and event formats, they need a login-shell environment when started from a GUI app, and their permissions must be set per run.
3. **Cloud agent APIs** (Cursor, Copilot, Jules). They run remotely and return PRs. But they need per-vendor auth and are in beta or alpha.

## Decision
Option 2 first, with option 3 as later adapters on the same interface. One adapter per CLI normalises its events into a common task-event shape (`docs/specs/agent-clis.md`, "Normalised TaskEvent mapping"). Runs default to read-only (AGENTS.md invariant 2).

## Consequences
- Easier: no key management; the user's agents bring their own tools and memory; Conjure stays a supervisor.
- Harder: CLI drift. Mitigated by contract tests on recorded transcripts, a version check at startup, and a tolerant parser.
- Harder: start-up environment (PATH, HOME, auth) when launched from a GUI app. The delegation spike must prove this on the Mac.
- **Tension: reuse vs isolation.** "The user's tools and skills come along" also means the user's hooks, MCP servers and plugins, which can widen a read-only run. For Claude, `--bare` isolates the run but drops the subscription login and needs an API key; without it, the repo's hooks and `.mcp.json` run with no trust dialog (`docs/specs/agent-clis.md` §4–5). The owner decides this in the delegation spike, based on the `user-config-cannot-escalate` result.

## Revisit when
A CLI drops headless mode or its stable event format, or a single cross-vendor agent protocol becomes standard.

## Sources
- `docs/specs/agent-clis.md` (checked 2026-11-10).
