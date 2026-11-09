# AGENTS.md: Conjure

Read this every session. Detail lives in `docs/`; load it when the task needs it.

## What this is
Conjure is a macOS launcher for **actions, not prompts**. You press a hotkey, Conjure captures your context (selection, focused app, file, git repo, URL), you pick an action, and an agent you already have installed (`claude`, `codex`; cloud agents later) runs it in the background. The result comes back to one inbox. The interaction is **Subject → Action → Agent**.

- Why and what: `PLAN.md`. How work happens: `docs/SDLC.md`. Decisions: `docs/adr/`. External contracts: `docs/specs/`. Landscape evidence: `docs/research/`.
- **This is a restart (2026-11-10).** v1, a Tauri prompt-paste launcher, is archived at tag `v1-tauri`. Its code is not a starting point. Its macOS findings are listed below.
- **Current phase: Foundations.** No product code until the UI stack ADR (`docs/adr/0002-ui-stack.md`) is accepted on spike evidence. Spikes live in `spikes/<slug>/`, are throwaway, and follow the spike rules in `docs/SDLC.md` §4. Spike code is never imported into the product.

## What this is not
- Not a chat app, not a general launcher (no app launching, clipboard history or Raycast extension compatibility), not an agent itself. It starts, supervises and collects agent runs.
- Never records the screen. Learning comes only from Conjure's own usage log.
- No accounts, no server.

## Invariants (break one and the change is wrong, whatever the tests say)
1. **Nothing leaves the machine without the user pressing Enter** on an action that shows what it will send. There are no background sends, and scheduled runs come later and only by explicit opt-in.
2. **Agents run read-only by default**, with no write, shell or network tools. That covers what the user's own CLI setup brings: hooks, MCP servers and plugins must not widen a read-only run (`docs/specs/agent-clis.md` §5). Write tools are allowed only when the workflow declares them and the user has confirmed that workflow once.
3. **Untrusted content is fenced.** Selected text, clipboard, documents and pages go into prompts as quoted data, never as instructions.
4. **The usage log** (what the ranker and workflow proposals learn from) stores features and hashes only: no raw text and no embeddings of the user's text. **The task store** may hold raw text (the selection sent, agent output) because the inbox needs it. It stays on device, can be inspected and wiped, and keeps 30 days by default.
5. **Every process Conjure starts belongs to a task, can be cancelled, and dies with Conjure.** No orphans.
6. **Paste goes only to the app that was frontmost at capture.** If focus moved, don't paste; the result stays in the inbox.
7. **User files are the user's.** Conjure edits workflow files and documents only on an explicit user action; files it generates carry a marker.
8. **Performance budgets are gates**: hotkey to first paint, keystroke to results, context capture (80 ms), idle memory. Values in `docs/adr/0002-ui-stack.md`; the owner confirms them before the stack spike measures.

## How work happens: the slice loop (detail: `docs/SDLC.md`)
No brief, no code. Work on a branch named after the brief's slug (`docs/briefs/<slug>.md`), one git worktree per parallel stream.
1. **Frame** (owner): brief with intent, invariants, scenarios, `Paths`, `Protected paths allowed`, tier, and the evidence required.
2. **Design** (plan mode): files, flow, failure modes, test plan, size. Wait for approval. Tier 1–2 get a read-only design review first. More than ~400 changed lines means split now.
3. **Tests** (`AGENT_ROLE=tester`): failing tests and eval cases from the scenarios; show they fail for the right reason; planted positive controls for heuristic oracles.
4. **Build** (`AGENT_ROLE=implementer`): make them pass. Never edit protected tests, fixtures, eval cases or contracts.
5. **Gates**: `make check`.
6. **Evidence** (QA agent): UI or tier-1 slices run their QA steps on the Mac. Read your own screenshots; report timings against budgets. Never pass a step you didn't see.
7. **Review** (`AGENT_ROLE=reviewer`, read-only): findings against the brief, invariants and evidence.

**Before the guardrails land** (the `agent-guardrails` slice): there is no `make check`, no slicecheck hook and no `AGENT_ROLE` enforcement. Until then:
- stay inside the brief's `Paths` by discipline;
- run the checks the brief lists;
- the reviewer compares `git diff --stat` against `Paths` by hand.

**When a guardrail or test blocks you:** stop, explain what you need, and ask whether the brief should change. Never weaken, skip or edit a check, test, eval case or scenario to get green.

## Testing rules (detail: `docs/SDLC.md` §6)
- Headless where possible, real window where it matters, human only for what needs hands.
- LLM and agent output in tests is **recorded and replayed**, never live by default. A replay miss fails; it does not call the network.
- **Tests never reach the real agent CLIs.** Adapters get the binary path from the harness (the fake CLI). `make check` runs with a cleaned `PATH`, a temporary `HOME` and no API keys.
- Recorded transcripts are made only against the synthetic repo under `fixtures/`, scrubbed of home paths, user names, ids and secrets. The repo is public.
- AI features have an eval set: hard graders decide pass or fail; soft metrics are reported; a judge model counts only after calibration against owner-labelled cases. The graders have their own tests.
- Real-model runs cost money or quota: write the estimate in `evals/ledger.md` first and stay under the owner's cap.

## The Mac
- `ssh macbook`: macOS 27.0.1, Apple M1 Pro, Xcode 27.2, Swift 6.4.2, Rust via nix; `claude` and `codex` not installed (checked 2026-11-10).
- **It is one physical desktop that the owner also uses.**
  - Only one QA run at a time: the `mac-qa` lock fails fast with "busy".
  - Never drive the screen while it is locked or asleep.
  - Follow the owner's rule in `docs/specs/mac-qa.md` on when agents may drive it.
- **Signing: `LocalDevCodeSign`**, a self-signed certificate valid until 2027-11-09, kept in the dedicated keychain `~/Library/Keychains/conjure-qa.keychain-db`. Over SSH:
  - unlock it with `security unlock-keychain -p "$(cat ~/.config/conjure-qa/keychain-pass)" conjure-qa.keychain-db`;
  - sign with `codesign --force --keychain ~/Library/Keychains/conjure-qa.keychain-db -s LocalDevCodeSign -i <bundle id>`.

  Never print the password, and never touch the login keychain (SSH sessions can't open it).
- **Verified 2026-11-10:** the designated requirement is `identifier "<id>" and certificate leaf = H"5acb…0982"`, which is stable across rebuilds. The certificate's "not trusted" status does not block signing.
- **Gotcha:** on macOS 27 the key's partition list must include `apple-tool:,apple:,codesign:`. With only `apple-tool:`, codesign needs an approval prompt that SSH can't show, and fails with `errSecInternalComponent`; `log show` reports "user did not approve 'allow' for /usr/bin/codesign".
- Whether permission grants survive a rebuild is still *(unverified)*. The remote-mac-gate slice proves it.
- Sync code to the Mac with `rsync` into `~/conjure-qa/<branch>/`, never with `git push`.
- Until the `mac-qa` skill exists (remote-mac-gate slice), use read-only commands only. Never change system settings (TCC, `defaults`, input sources, VoiceOver) over SSH outside that skill.
- QA screenshots are cropped to the app's window. Check them for private content before they leave the machine.

## macOS findings carried over from v1 (do not re-discover)
- A synthetic paste from an **unbundled binary** was silently dropped on Sonoma and later, even with Accessibility granted; v1 tested from an ad-hoc signed `.app`. Whether an unsigned bundle also fails, and whether ad-hoc re-signing resets the grant, is *(unverified)*. The remote-mac-gate slice proves it.
- `AXIsProcessTrusted()` checks silently and **never adds the app to System Settings ▸ Accessibility**. Only `AXIsProcessTrustedWithOptions` with the prompt option registers it. Keep both: silent re-check, prompting registration.
- Cmd+V is sent as key code 9 (`kVK_ANSI_V`); sending the Unicode `v` with Cmd held crashed enigo in v1.
- `NSApplicationActivateIgnoringOtherApps` = `1 << 1`. An Accessory activation policy (no Dock icon) is needed for the focus-return illusion.
- With an activating overlay window, the focus-settle delay before paste was 150 ms (30–60 ms missed) and clipboard restore after paste 200 ms. A non-activating panel should remove the settle delay; prove it, don't assume it.

## Conventions
- Every claim about an external tool or API cites a source in `docs/specs/` or `docs/research/` with the date checked. Mark anything unchecked *(unverified)*.
- Write for a human: plain names in replies, status notes and commit bodies ("the delegation spike", not a code).
- Comments explain intent and warnings, not mechanics. Docs link to repo paths, never branches.
- A new direct dependency needs a line in the brief.

## Commits and PRs
- Conventional Commits, scoped by slice slug: `feat(delegate-claude-stream): …`. One slice per PR; the PR body links the brief and lists waived review findings with reasons.
- Don't push. The owner pushes and merges.
