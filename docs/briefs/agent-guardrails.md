# agent-guardrails

**Milestone:** Foundations · **Tier:** 2 (these are the oracles for the process itself; a wrong guardrail makes every later check wrong) · **Platforms:** linux (stack-neutral)

## Intent
The slice loop depends on role separation and scope checks, and none exist yet. This slice puts the stack-neutral agent environment in place **now**, in parallel with the remote-Mac gate, so the spikes and every slice after them run with guardrails. The source practice makes the agent environment the first slice (`~/lab/agent-commerce/SDLC.md` §6). The stack-specific skeleton waits for ADR 0002 (`repo-skeleton`).

## Invariants touched
- None in the product. The process rules in `AGENTS.md` ("When a guardrail or test blocks you").

## Acceptance scenarios
- `slicecheck-blocks-outside-paths`: with `AGENT_ROLE=implementer` and the active brief's `Paths` excluding `src/x`, an Edit to `src/x` is blocked by the `PreToolUse` hook.
- `slicecheck-protects-oracles`: an implementer Edit to a protected path (`fixtures/**`, `evals/**`, `docs/specs/**`, test files) is blocked unless the brief's `Protected paths allowed` lists it.
- `reviewer-readonly`: with `AGENT_ROLE=reviewer`, any Edit or Write is blocked.
- `brief-edits-planner-only`: edits to `docs/briefs/**` are blocked outside `AGENT_ROLE=planner`.
- `scope-in-ci`: `make scope` fails a diff that touches paths outside the brief, so bypassing the hook through the shell still fails.
- **Positive controls:** each rule has a planted violation in the tests that proves the check can fail.
- `check-minimal`: `make check` runs `make scope`, shellcheck on scripts, a link check on `docs/`, and a secrets scan, and is green on a clean tree.

## Evidence required
- Test output for every scenario, including the positive controls. No Mac evidence needed.

## Contract impact
Adds the Commands table to `AGENTS.md` (`make check`, `make scope`). The brief template's `Paths` sections become machine-read.

## Paths
- `.claude/hooks/**`
- `.claude/settings.json`
- `.claude/skills/write-brief/**`
- `.claude/skills/review-slice/**`
- `tools/slicecheck/**`
- `Makefile`
- `.github/workflows/check.yml`
- `AGENTS.md`

## Protected paths allowed
- none

## New dependencies
- Port `~/lab/agent-os/.claude/hooks/slicecheck.sh` and its tool. agent-os's is about 770 lines of Go. If a port to a small script cannot stay under ~400 lines, split the slice: hook and scope first, CI and skills second. Name the language in the design.

## Out of scope
- The stack skeleton, the test harnesses, the replay cache and the eval runner (`repo-skeleton`, `oracle-harnesses`).

## Done when
- All scenarios and positive controls pass locally and in CI.
- `AGENTS.md` drops its "Before the guardrails land" note.
- Expected size: ~400 lines; split as above if over.
