# Slice briefs

One brief per slice, from `0000-template.md`. The brief's slug names its branch, scenarios, eval cases and commit scope. No brief, no code.

## Foundations milestone (Nov–Dec 2026)

| Order | Brief | Tier | Depends on | Status |
|---|---|---|---|---|
| 1 | [agent-guardrails](agent-guardrails.md): slicecheck hooks, `make scope`, a minimal `make check`, brief and review skills | 2 | — | ready |
| 1 | [remote-mac-gate](remote-mac-gate.md): agents build, run, drive and screenshot on the MacBook over SSH, safely | 2 | owner decisions 2–3 in the brief | waiting on owner |
| 2 | [stack-spike](stack-spike.md): the same thin panel in Swift and GPUI, measured by one harness on the Mac; decides ADR 0002 | 2 | remote-mac-gate, budgets confirmed | blocked |
| 2 | [delegation-spike](delegation-spike.md): hotkey → context → confirm → `claude -p` → stream → notification → inbox; the capture matrix; the Q1 go/no-go | 1 | remote-mac-gate, owner decisions 1–2 in the brief | blocked |
| 3 | `repo-skeleton`, then `oracle-harnesses` (see [repo-bootstrap](repo-bootstrap.md)) | 3, then 2 | ADR 0002 accepted | not written yet |

Streams: agent-guardrails and remote-mac-gate in parallel, then the two spikes in parallel. Each stream gets its own git worktree; Mac QA runs one at a time behind the lock.

## Owner tasks the agents cannot do
**Before remote-mac-gate:**
- [x] Create a signing identity on the Mac: `LocalDevCodeSign`, self-signed (2026-11-10).
- [x] Put it in a dedicated signing keychain that SSH sessions can unlock; signing over SSH checked (2026-11-10).
- [ ] Set the rule for when agents may drive the Mac's screen.
- [ ] Approve which process holds the Accessibility and Screen Recording grants (proposed in that slice's design), then grant them once.

**Before the stack spike:**
- [ ] Confirm or change the budgets in ADR 0002.
- [ ] Add a Japanese input source, and be at the Mac for the IME and VoiceOver checks.
- [ ] Try both candidates for 10 minutes and rank the look and feel.

**Before the delegation spike:**
- [ ] Decide auth vs repo config for `claude -p` (decision 1 in the brief).
- [ ] Set the spend cap in `evals/ledger.md`.
- [ ] Install and log in to `claude` (and optionally `codex`) on the MacBook.
- [ ] Install the capture-matrix apps that are missing (VS Code, Cursor, Zed, Ghostty).
- [ ] Use the spike for 3 working days and make the go/no-go call.
