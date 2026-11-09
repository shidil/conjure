# Conjure: plan

*2026-11-10. This is a restart from scratch (ADR 0001). v1, the Tauri prompt launcher, is archived at tag `v1-tauri`. The evidence behind this plan is in `docs/research/2026-11-landscape.md`. The owner's working review doc is [Conjure: Product Review & 2027 Direction](https://claude.ai/artifact/YXy9ZD2EwQbgqjkDn3oC5a); the repo copy wins where they differ.*

## 1. Why

v1 did one thing: hotkey, fuzzy search, then paste a saved prompt. It shipped on 2026-06-04 and then went unused, including by its author. Prompts moved into the agents themselves (skills, slash commands, MCP), and hotkey-paste is now a commodity: six or more indie Mac apps do exactly that (`docs/research/2026-11-landscape.md`).

The repeated work did not go away. It moved. The same few things still get done many times a day:
- "fix this stack trace in this repo"
- "review this branch the way I did last time"
- "find where we promised that"
- "turn this thread into a ticket"

Each one takes copying context, switching to an agent, writing the ask, waiting, and copying the result back. That loop is what Conjure removes.

## 2. What

**Conjure is a launcher for actions, not prompts.** It is the fastest way to hand a task to the right agent with its context attached, and to get the result back without waiting.

```
hotkey ─► context captured ─► pick an action ─► an agent runs it in the background ─► result in the inbox
          (selection, app,     (ranked by what     (claude, codex, later the            (paste it, open the PR,
           file, repo, URL)     you do here)        cloud agents)                         continue, retry)
```

The interaction is a sentence: **Subject → Action → Agent**. `⌥.` repeats the last action on a new subject. Conjure notices actions you repeat and offers to make them one key.

### What makes it different
From the 2026-11-09 landscape scan (`docs/research/2026-11-landscape.md`) of 8 new launchers, Raycast, Spotlight and the ChatGPT and Claude apps:

| Property | Chat window | Prompt or snippet tool | Conjure |
|---|---|---|---|
| Context | you paste it in | `{{selection}}` at best | captured at the hotkey, before you type |
| Output | text | text | an action: an agent run, a workflow, a search |
| Waiting | you wait in the chat | none | fire and forget; results come back to one inbox, whoever ran them |
| Agents | one vendor | your API key | the agents you already have installed, with your existing sign-in |
| Learning | chat memory | none | ranks actions by context; proposes workflows from your repeats |
| Speed | seconds | fast | a measured budget, published |

**The two lanes nobody owns:** delegating to any vendor's agent with one inbox, and workflows learned from your own usage log, not from recording your screen. Raycast (agents and Automations since v2.3, 2026-09-11) is the direct threat. Conjure does not try to match it on breadth.

### Who
First, the author: someone who lives in coding agents and terminals on a Mac. Then people like them. Success is measured by daily use, not by downloads.

## 3. Non-goals
- Not a chat app. There is no conversation view beyond what one task needs.
- Not a general launcher. No app launching, calculator, clipboard history or Raycast extension compatibility; four competitors already have those.
- No screen recording, ever. Learning uses Conjure's own usage log.
- Not an agent. Conjure starts, supervises and collects agent runs; it does not plan or edit code itself.
- No accounts and no server in 2027.

## 4. Platforms
**The best macOS experience comes first, even if it is the only platform.** Linux is wanted but secondary. The stack is decided by a head-to-head spike (`docs/adr/0002-ui-stack.md`). Development happens on a Linux machine, and agents check macOS behaviour on the MacBook over `ssh macbook`.

## 5. Milestones
Each milestone ends at a gate. The gate is about **use**: if it fails, the plan narrows; it does not push on.

| Milestone | Delivers | Done when |
|---|---|---|
| **Foundations** (Nov–Dec 2026) | Agent guardrails, the remote-Mac gate, the stack spike, the delegation spike, then the repo skeleton and test harnesses (`docs/briefs/README.md`) | Stack ADR accepted on spike evidence; `make check` and the Mac gate run from this machine; **the delegation spike's go/no-go passes** (15 real delegations in 3 days, 10 results used). If it fails, stop and rethink |
| **Delegate with context** (2027 Q1) | Context capture, the agent runtime (`claude`, `codex`), the task store, the inbox, notifications | The author delegates through Conjure on at least 5 tasks per working day for 4 weeks; hotkey to first paint within budget. **If this fails, stop.** |
| **Workflows and repeat** (Q2) | Workflow files with steps, `⌥.`, the contextual ranker, Developer ID and notarization | 3 or more workflows in weekly use; the ranker's top pick is right at least 60% of the time. Otherwise stay a delegation tool |
| **Search by meaning** (Q3) | A local semantic index over folders you choose; passages become subjects for any action | Used 3 or more times a day; p95 query under 150 ms on 10k documents; indexing only when idle and on AC power |
| **Learned workflows and cloud agents** (Q4) | Workflows proposed from repeats in the usage log; Cursor, Copilot and Jules adapters; a beta for about 25 people | At least 1 in 3 proposals accepted; 25 weekly users by 2027-12-15. Otherwise stay a personal tool |

## 6. Risks
| Risk | Response |
|---|---|
| The author doesn't change habit: the terminal agent is "good enough" | The Foundations spike must be pleasant to use daily before the Q1 build starts |
| Reading the selection through Accessibility is unreliable (Electron apps, GPU terminals) | A probe across 10 real apps in the delegation spike; a Cmd+C fallback with clipboard restore |
| Agent CLIs change their flags and event formats | One adapter per CLI, contract tests on recorded transcripts, a version check at startup |
| Prompt injection from selections and documents into agents with tools | Read-only by default, fenced untrusted content, confirmation before writes (invariants in `AGENTS.md`) |
| Raycast ships cross-vendor delegation | Speed and the learned-workflow lane; re-check the landscape every quarter |
| One developer's review attention | The slice loop with risk tiers (`docs/SDLC.md`); at most 2–3 parallel streams |

## 7. Status
- 2026-11-10: restart. v1 archived at `v1-tauri`. Planning artefacts written: this plan, `AGENTS.md`, `docs/SDLC.md`, ADRs 0001–0005, the Foundations briefs, the agent-CLI contract note (`docs/specs/agent-clis.md`) and the landscape evidence. An independent review's findings were applied the same day. No product code yet. Next: the owner tasks in `docs/briefs/README.md`.
