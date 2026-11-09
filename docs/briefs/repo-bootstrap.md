# repo-bootstrap (split)

This brief was split on 2026-11-10 after review: as one slice it would have been about 1,500 lines with mixed tiers. Its parts:

| Slice | Tier | When | What |
|---|---|---|---|
| [agent-guardrails](agent-guardrails.md) | 2 | now, stack-neutral | slicecheck hooks, `make scope`, a minimal `make check`, the write-brief and review-slice skills, CI for the checks |
| `repo-skeleton` (brief to write) | 3 | after ADR 0002 is accepted | the stack's project files, format, lint and unit tests in `make check`, CI on Linux, and the hosted-macOS-CI decision if the stack needs it |
| `oracle-harnesses` (brief to write) | 2 | after `repo-skeleton` | the contract-test harness for recorded transcripts, the fake agent CLI, the replay cache (a miss fails), the offline eval runner with tested graders, the cleaned test environment (no real CLIs, temporary `HOME`), the adversarial review workflow |

The two briefs still to write are drafted when ADR 0002 is accepted, because their paths and toolchain depend on the stack.
