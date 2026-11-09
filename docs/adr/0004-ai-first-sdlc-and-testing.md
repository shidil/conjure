# 0004: Build with the AI-first slice loop and the AI testing oracle stack

- **Status:** accepted
- **Date:** 2026-11-10
- **Decided by:** owner

## Context
v1 was built phase by phase with TDD, but its tests could not see the things that went wrong. Hot reload was advertised but never wired up; the paste path had no automated test. Since then the owner has used a stronger process:
- the AI-native SDLC in agent-commerce/agent-os: briefs, role-separated agents, slicecheck hooks, risk tiers;
- the AI testing practice in Freeboard/Owl and nsh-pos: headless UI tests, offscreen screenshots that agents read, agent-run real-window QA, adversarial review workflows as gates, eval sets with tested graders, calibrated judges, recorded LLM replay, cost ledgers.

## Options considered
1. TDD per phase, as in v1. It is known, but agents grade their own work, and UI and agent behaviour go unchecked.
2. **The slice loop with the oracle stack** (chosen).

## Decision
Conjure follows `docs/SDLC.md`: the slice loop, risk tiers, role separation enforced by hooks, and the oracle stack in §6. That stack covers unit and property tests, contract tests on recorded agent transcripts, a fake agent CLI, headless UI with offscreen screenshots, the Mac gate over SSH, performance budgets, AI evals, adversarial review and a short human checklist.

## Consequences
- Every UI or tier-1 change carries evidence from the Mac, not a claim.
- Setup cost: the bootstrap slice and the remote-Mac gate slice come before product work.
- Live model calls never run in the default test path, so tests are free and deterministic. Real-model runs are deliberate and logged.

## Revisit when
The health metrics in `docs/SDLC.md` §9 stay unhealthy for 3 weeks, for example rework above 25%.

## Sources
- `~/lab/agent-commerce/SDLC.md` (2026-11-07), `~/lab/agent-os/AGENTS.md`
- `~/lab/gpui-spike/docs/owl-spec.md` (gates, QA scripts, adversarial review), `~/lab/gpui-spike/.claude/workflows/owl-adversarial-review.js`
- `~/lab/nsh-pos/evals/README.md` (eval cases, hard graders, soft metrics, judge)
