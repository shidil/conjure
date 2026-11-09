# <slice-slug>

**Milestone:** <from PLAN.md> · **Tier:** 1 | 2 | 3 · **Platforms:** mac | mac+linux

## Intent
One paragraph: what changes for whom, and why now.

## Invariants touched
- e.g. "AGENTS.md 5: every process belongs to a task and dies with Conjure"

## Acceptance scenarios
- `<scenario-slug>`: Given … When … Then …
- Failure: Given … When <failure injected> Then …

## Evidence required
<!-- What the QA agent must bring back. Screenshots it read, timings against budgets, logs. "None" only for tier 3 non-UI slices. -->
- Mac: …
- Linux: …

## Contract impact
None | new spec in docs/specs/ | changes a recorded transcript or eval case (needs owner approval)

## Paths
<!-- Machine-read by slicecheck once the bootstrap slice lands: one backticked glob per bullet. Edits and the PR diff must stay inside. -->
- `…/**`

## Protected paths allowed
<!-- Test oracles, fixtures, recorded transcripts, eval cases and specs this slice may change. -->
- none

## New dependencies
- none

## Out of scope
- …

## Done when
- Scenarios pass; evidence attached; docs updated: …
- Expected size: ~N lines
