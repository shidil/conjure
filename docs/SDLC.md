# How Conjure is built: AI-first SDLC

*2026-11-10. Adapted from `~/lab/agent-commerce/SDLC.md` (2026-11-07), the process used in agent-os, and from the AI testing practice in Freeboard/Owl (`~/lab/gpui-spike`) and nsh-pos (`~/lab/nsh-pos/evals`). Where this file and those differ, this file wins for Conjure.*

## 1. The core idea

Coding agents make writing code cheap. They don't make knowing what's correct cheap. With one engineer, the scarce things are **attention** (review, decisions) and **correctness**: what Conjure sends off the machine, what an agent may change, and what gets pasted where.

1. **The human owns intent and invariants; agents own volume.** The owner writes briefs, invariants and acceptance scenarios. Agents produce designs, tests, code, docs and reviews against them.
2. **Nothing grades itself.** Every "done" is checked by something other than the agent that did the work: deterministic gates first, an independent reviewer second, the human last.
3. **The repo is the source of truth, not chat.** Plan, briefs, ADRs, specs, scenarios, tests. Any session can be thrown away and restarted from the repo alone.
4. **Small, verifiable slices.** One slice is one reviewable change ending with green gates. Review capacity sets the pace.
5. **Evidence over claims.** UI work is "done" when an agent has seen it, through screenshots it read, measurements it took, or a QA script it ran, on the platform that matters (the Mac).

## 2. Roles

| Role | Who | Owns | Must not |
|---|---|---|---|
| Owner / architect | Human | `PLAN.md`, priorities, invariants, ADR decisions | Delegate decisions on what leaves the machine, agent permissions, or paste targets |
| Planner | Agent (`AGENT_ROLE=planner`) | Draft briefs and ADRs for the owner to edit | Write code |
| Designer | Agent in plan mode | Implementation plan, failure modes, test plan, size estimate | Write code before the plan is approved |
| Tester | Fresh agent (`AGENT_ROLE=tester`) | Tests and eval cases from the brief | See or write the implementation |
| Implementer | Fresh agent (`AGENT_ROLE=implementer`) | Code that makes the approved tests pass | Edit protected tests, fixtures, eval cases or contracts; widen scope |
| Reviewer | Fresh agent, read-only (`AGENT_ROLE=reviewer`) | Findings against the brief, invariants and ADRs | Fix things itself |
| QA agent | Fresh agent | Runs QA scripts on Linux and on the Mac over `ssh macbook`; reads its own screenshots | Change code; pass a step it didn't see |
| Researcher | Subagent | External facts with sources (`docs/specs/`) | Make decisions |

The bootstrap slice enforces the role split with tooling: a `PreToolUse` hook (slicecheck) that blocks edits outside the brief's paths and to protected paths, `make scope` on the whole diff, and read-only tool sets for reviewers.

## 3. Artefacts

```
PLAN.md                    why, what, milestones, status
AGENTS.md                  ≤150 lines, loaded every session: identity, invariants, commands, the loop
docs/SDLC.md               this file
docs/adr/                  one decision per file (template: 0000-template.md)
docs/briefs/<slug>.md      slice briefs (template: docs/briefs/0000-template.md)
docs/specs/                external contracts with sources (agent CLIs, macOS APIs)
docs/qa/                   QA scripts (agent-run) and human checklists
evals/<feature>/           eval cases for AI features (dataset + graders)
.claude/hooks/, skills/, workflows/   guardrails, repeatable procedures, the adversarial review
```

**Naming:** a brief, its branch, its scenarios and its eval cases share one descriptive slug, e.g. `delegate-claude-stream`. The slug is the traceability. There are no numeric IDs.

**Write for a human.** In replies, status notes and commit bodies, use plain names ("the delegation spike"), not codes. When a code helps someone find their way, put it after the plain name once.

## 4. The slice loop

```
1 Frame ─► 2 Design ─► 3 Tests ─► 4 Build ─► 5 Gates ─► 6 Evidence ─► 7 Review ─► 8 Merge ─► 9 Learn
 human      agent      agent      agent      machine    QA agent      agent+human   human      human
```

1. **Frame** (human, 20–40 min): the brief: intent, invariants touched, acceptance scenarios (Given/When/Then), `Paths`, `Protected paths allowed`, tier, evidence required, done definition. *Exit:* you can say what "correct" means without looking at code.
2. **Design** (plan mode; human approves): files, flow, failure modes, test plan, expected size. For tier 1–2, a read-only review of the design comes before the tests. If the estimate passes ~400 changed lines, split now. *Exit:* plan approved.
3. **Tests** (fresh agent, no implementation in context): scenarios become failing tests and eval cases. Show they fail for the right reason. A heuristic oracle includes planted positive controls that prove each check can fail. The human reviews the tests for tier 1–2.
4. **Build** (fresh agent): make the tests pass, under ~400 changed lines. Hooks block edits to protected paths. A needed change goes back to step 1.
5. **Gates** (machine): `make check`, see §6. No gate is skipped or weakened to get green.
6. **Evidence** (QA agent): for anything a user sees or feels, run the slice's QA steps on the Mac (`make mac-qa`) and, if the stack allows, on Linux. Screenshots are read by the agent and attached to the PR. Measurements are compared with the budgets.
7. **Review**: a reviewer agent reads the brief, diff, ADRs, AGENTS.md and the evidence, and reports spec mismatches, invariant risks, missing failure handling, scope creep and needless complexity. It adds a security pass for anything in tier 1. Then the human reviews, at the depth set by the tier.
8. **Merge**: conventional commit, squash, PR body links the brief and lists any waived findings with reasons. Docs touched by the change are updated in the same PR.
9. **Learn**: the same agent mistake twice gets an `AGENTS.md` line or a hook. An escaped bug gets a failing scenario first. A procedure done three times becomes a skill.

**Evidence privacy:** the repo is public. Screenshots are cropped to the app's window and checked for private content before they are attached to a PR. Anything doubtful stays local in `target/mac-qa/`.

### Spikes

A spike answers a question; its code is thrown away. The loop changes:
- **Deliverables** are QA evidence, written findings (a spec note, gotchas for `AGENTS.md`, an ADR amendment) and fixtures, not code.
- Steps 3 and 4 merge into **one builder agent**; no failing-first unit tests are required. Scenarios are proven by Mac evidence: screenshots, timings, `pgrep` output.
- A **separate QA agent** collects the evidence, and a **separate reviewer** checks the findings against the evidence. The builder never grades its own spike.
- **The tier sets review depth**, not ceremony. For a tier-1 spike, the owner reviews the permission flags, what is sent, and the evidence line by line.
- Spike code lives in `spikes/<slug>/`, is never imported by product code, and is excluded from the adversarial review.

### Adversarial review (before each milestone gate)

`.claude/workflows/conjure-adversarial-review.js` follows the Freeboard/Owl pattern:
1. Independent finders per area.
2. For each finding, two skeptics: one tries to refute it, one tries to reproduce it.
3. Fixers write a failing-first test for each confirmed finding.
4. A final gate agent checks every fix.

- **Scope:** product code and tests. `spikes/` is excluded.
- **Severities** are defined against the invariants:
  - *Critical:* content sent without Enter; a write, shell or network action by a read-only run; a paste into the wrong app; an orphan process; raw text in the usage log; a secret in the repo.
  - *High:* a budget missed at the gate; a crash or hang on a documented path; a lost task result.
  - *Medium/low:* everything else.
- **The gate passes** only when no confirmed or plausible critical or high finding is open, and each fix has a failing-first test or a recorded reason.

## 5. Risk tiers

| Tier | Touches | Extra | Human review |
|---|---|---|---|
| **1: Critical** | Starting agents and their permissions (including what the user's CLI config can add); anything that sends user content off the machine; paste into other apps; process supervision (orphans, kill); Accessibility, Screen Recording and other permissions in the product; secrets; writes to user files | Owner co-writes the scenarios; failure-injection tests; security review pass; ADR if a new rule | Line by line, tests included; run the QA step by hand once |
| **2: Product** | Ranking, workflow format, inbox behaviour, the index, the panel's interaction model | Owner reviews the tests and eval cases; one scenario per behaviour | Tests + core logic; skim glue |
| **3: Mechanical** | Scaffolding, CI, docs, build scripts, visual polish with no behaviour change | Gates only | Skim |

When unsure, use the higher tier. A slice that mixes tiers is split.

## 6. Testing: the oracle stack

Cheapest first. Each layer catches what the one before misses. The testing rule from Freeboard/Owl applies: **headless where possible, real-window where it matters, human only for what needs hands.**

| # | Layer | What it checks | Runs |
|---|---|---|---|
| 1 | **Unit and property tests** | Pure core: event normalisation, workflow parsing (unknown keys preserved), ranker maths, store migrations, budget arithmetic | every `make check` |
| 2 | **Contract tests on recorded transcripts** | Each agent CLI adapter parses real `claude -p` / `codex exec` event streams, recorded once and checked in, with no cost and no network. A version check flags when a CLI drifts | every `make check` |
| 3 | **Fake agent CLI** | A scripted binary that emits event streams, hangs, crashes, floods, spawns children, or asks for input. It proves the supervisor's cancel, timeout, orphan kill and malformed-event handling | every `make check` |
| 4 | **Headless UI tests + offscreen screenshots** | Panel states (empty, results, running, failed, inbox) rendered offscreen to PNGs, light and dark; the agent reads them. Golden images only for states that are stable | every `make check` (Linux where the stack allows; Mac otherwise) |
| 5 | **Mac gate over SSH** | `make mac-qa`: build and sign on the MacBook, launch, drive the QA script, capture screenshots and timings, bring back the evidence | per UI or tier-1 slice; a scheduled nightly run on `main` once product code exists (owner sets it up) |
| 6 | **Performance budgets** | Hotkey to first paint (p50/p95), keystroke to results, idle memory, indexing energy, measured by a harness on the Mac | per slice touching the panel or the index; at each gate |
| 7 | **AI evals** | For intelligence features: action ranking, intent parsing, workflow proposals. A case dataset with hard graders (pass/fail) and soft metrics (overreach, consistency, latency, tokens). An optional judge model, trusted only after calibration against owner-labelled cases. **The graders are tested too.** An offline deterministic provider runs in every `make check`; real-model runs are budgeted and logged in a cost ledger | offline: every check; real model: per AI slice and at gates |
| 8 | **Adversarial review** | Finders plus refuters across the codebase | at each milestone gate |
| 9 | **Human checklist** | Only what needs hands and eyes: feel, permission dialogs, trust | at each milestone gate, about 30 min |

**Coverage:** every brief scenario has a test; every tier-1 invariant has a failure-injection test; every AI feature has an eval set with an offline gate. No line-coverage target.

**LLM output in tests is never live by default.** Real responses are recorded once and replayed by content-addressed cache, as Owl's `pilot_replay` does. A replay miss fails the test instead of calling the network.

## 7. Agent environment

- `AGENTS.md` ≤ 150 lines; detail lives in `docs/` and is linked, so agents load it when needed.
- **Skills** (each earns its place by being repeated): `write-brief`, `review-slice`, `mac-qa` (run a QA script over `ssh macbook`, read the screenshots, report), `record-transcript` (capture a real agent CLI run as a contract fixture), `add-eval-case`.
- **Hooks:** slicecheck on Edit/Write by role; the formatter after edits; on Stop, the fast test target, with failures sent back.
- **Session hygiene:** one slice per session; separate fresh contexts for tester, implementer, reviewer and QA; paste the brief path, not a summary.
- **Parallelism:** at most 2–3 diff-producing streams, **each in its own git worktree**. Research subagents don't count.
- **The Mac is one shared desktop.** Streams build in parallel, but Mac QA runs one at a time behind the `mac-qa` lock. Agents drive the screen only under the owner's rule in `docs/specs/mac-qa.md`.
- **Tests never reach real agent CLIs or the network:** a cleaned `PATH`, a temporary `HOME`, no API keys, and the fake CLI path injected by the harness.
- **Never auto-approve:** `git push`, anything touching credentials, `ssh macbook` commands that change system settings (TCC, defaults) outside the `mac-qa` skill.

## 8. Cadence

| When | What |
|---|---|
| Monday | Turn the milestone into 4–8 briefs, ordered by dependency and risk |
| Daily | Morning: frame and review. Afternoon: agents build while you review the last slice and draft the next |
| Friday | An end-to-end demo of the newest working thing (a spike during Foundations, Conjure itself from Q1, used for an hour of real work); update `PLAN.md` status; a learning pass on `AGENTS.md`, skills and hooks |
| Milestone end | Adversarial review, human checklist, then go/no-go against the milestone's "done when". Anything unmet becomes a brief |

## 9. Health metrics (weekly)

| Metric | Healthy |
|---|---|
| Slices merged | 8–15 once product work starts (Foundations has about 6) |
| Rework rate (second build pass after review) | < 25% |
| Escaped defects in tier 1 | → 0 |
| Gate-weakening events | 0 |
| Average slice diff | < 400 lines |
| Flaky tests | < 1% |
| Daily Conjure uses by the author | rising; the milestone gates depend on it |

## 10. Anti-patterns to refuse
- "Make CI green." A failing test is evidence; changing it needs a brief change.
- The implementer writing or editing the tests that judge it.
- Claiming a UI works without a screenshot or measurement from the Mac.
- Live model calls in the default test run.
- Trusting a judge model before it is calibrated.
- Accepting a claim about an agent CLI or macOS API without a source in `docs/specs/`.
- "While you're there…" scope additions.
