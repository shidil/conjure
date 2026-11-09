# 0005: Adaptiveness comes from Conjure's own usage log, never from screen capture

- **Status:** proposed
- **Date:** 2026-11-10
- **Decided by:** owner

## Context
"Intelligence and adaptiveness" is a core differentiator: rank actions by context, and propose one-key workflows from repeated tasks. There are two sources to learn from: watching the screen, or watching Conjure's own use.

The 2026-11-09 scan found that screen-capture memory tools burned trust:
- Meta bought Rewind/Limitless and switched off its capture in Dec 2025.
- Windows Recall shipped an unencrypted database and is now blocked by Signal, Brave and AdGuard.
- screenpipe moved to a source-available licence.

No launcher yet proposes workflows from repeats.

## Options considered
1. **Screen and activity capture.** The richest signal, but it carries the trust and permission cost (Screen Recording) and the backlash above.
2. **Conjure's own usage log** (proposed). Each invocation records the action, the subject type, the app bundle id, the file type, the repo, the hour, the agent and the outcome. The log holds no raw text and no embeddings of the user's text, only features and hashes (AGENTS.md invariant 4). Clustering similar free-text requests reads from the task store, which keeps raw text locally for 30 days by default. It is a weaker signal, but it is private by construction.

## Decision
Option 2. The ranker uses contextual frecency first (how likely an action is given app, file type and hour). Workflow proposals come from repeated action sequences and from clusters of similar free-text delegations. Proposals appear only inside the panel, never as pop-ups. The log can be inspected and wiped (AGENTS.md invariant 4).

## Consequences
- The learning lane (proposing workflows) depends on people using Conjure enough to generate repeats. That is another reason the Q1 gate is about daily use.
- Eval sets for ranking and proposals are built from logged features, replayed offline.

## Revisit when
Proposals from the usage log are accepted less than 1 in 5 times after 8 weeks of use, and the owner wants to consider opt-in, local, app-level signals (still no screen capture).

## Sources
- `docs/research/2026-11-landscape.md` (2026-11-09), section "Memory and screen capture".
