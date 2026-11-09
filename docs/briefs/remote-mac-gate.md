# remote-mac-gate

**Milestone:** Foundations · **Tier:** 2 (it creates a process with Accessibility and Screen Recording that SSH sessions can drive on the owner's desktop; owner reviews the design) · **Platforms:** mac (driven from linux)

## Intent
Every later slice needs evidence from the Mac, and agents work on the Linux machine. This slice gives agents one dependable, safe way to work with the MacBook (`ssh macbook`):
1. sync a working tree with `rsync` into `~/conjure-qa/<branch>/`;
2. build and sign a `.app` with a **stable identity**;
3. launch it and drive it (hotkey, typing, keys);
4. capture window-cropped screenshots and timings;
5. bring the evidence back to `target/mac-qa/<run-id>/` for the agent to read.

It is the "real window" layer of the AI testing loop for macOS, and it comes first because both spikes depend on it.

## Owner decisions before design
1. **Signing identity: decided 2026-11-10.** The owner created `LocalDevCodeSign`, a self-signed certificate (SHA-1 `5ACB776F…0982`, valid to 2027-11-09). Each spike and the probe get a fixed bundle id.

   Checked over SSH the same day: signing fails with `errSecInternalComponent`, because SSH sessions cannot open the login keychain. **Owner setup** (at the Mac; the passwords stay with the owner):
   1. Export the identity from Keychain Access as a `.p12` with a temporary password.
   2. Create a dedicated keychain and keep it from auto-locking:

      ```sh
      security create-keychain -p "<KC_PW>" conjure-qa.keychain-db
      security set-keychain-settings conjure-qa.keychain-db
      ```
   3. Import the identity for codesign and allow codesign to use the key without a prompt:

      ```sh
      security import <file>.p12 -k conjure-qa.keychain-db -P "<P12_PW>" -T /usr/bin/codesign
      security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "<KC_PW>" conjure-qa.keychain-db
      ```
   4. Add it to the search list, keeping the login keychain:

      ```sh
      security list-keychains -d user -s conjure-qa.keychain-db login.keychain-db
      ```
   5. Save `<KC_PW>` in `~/.config/conjure-qa/keychain-pass` (mode 600). Delete the `.p12`.

   The harness then runs `security unlock-keychain -p "$(cat ~/.config/conjure-qa/keychain-pass)" conjure-qa.keychain-db` before signing. The file protects only this throwaway development identity, never the login keychain.

   **Done and checked 2026-11-10.** A compiled probe signed over SSH; its designated requirement is tied to the certificate's leaf hash, not the binary's hash. The first attempt failed until the key's partition list held `apple-tool:,apple:,codesign:`, not `apple-tool:` alone. The scenario `mac-qa-signs-over-ssh` below turns this into a repeatable check.
2. **When agents may drive the screen.** Choose one: only when the owner says so, or any time the Mac is idle and unlocked. The rule is written in `docs/specs/mac-qa.md`.
3. **Which process holds the grants.** The design proposes one, for example a LaunchAgent helper in the GUI session that SSH talks to, rather than granting `sshd` or a terminal. The owner approves it, since it can type into and screenshot the live desktop.

## Invariants touched
- No product invariants. Tooling rules:
  - no TCC or `defaults` change over SSH except through the approved helper;
  - screenshots are cropped to the app under test;
  - one run at a time.

## Acceptance scenarios
- `mac-qa-roundtrip`: Given the signed probe app in `spikes/mac-qa-probe/`. When an agent runs `make mac-qa SCRIPT=docs/qa/probe.md` on Linux. Then the app builds on the Mac, launches, receives a synthetic hotkey and typed text, and a window-cropped screenshot plus a timings JSON land in `target/mac-qa/<run-id>/`. The agent reads the screenshot and confirms the typed text is visible.
- `mac-qa-frontmost-probe`: the harness reports which app is frontmost before, during and after the probe shows its panel. The stack spike needs this check.
- `mac-qa-signs-over-ssh`: from a fresh SSH session, the harness unlocks the signing keychain and signs the probe with `LocalDevCodeSign`. `codesign -dr -` shows a designated requirement tied to that certificate, not `cdhash`.
- `mac-qa-grant-survives-rebuild`: rebuild and re-sign the probe twice → `AXIsProcessTrusted()` still returns true and the screenshot still works, with no owner action. This also settles the *(unverified)* claim in `AGENTS.md` about ad-hoc re-signing.
- `mac-qa-clean-exit`: after the run, no harness or app process is left on the Mac (`pgrep`).
- `mac-qa-busy`: a second run while one holds the lock fails within 2 s with "busy".
- Failure: the screen is locked or the display is asleep → the run refuses before driving anything and says why. During a run the display is kept awake (`caffeinate -u`).
- Failure: `ssh macbook` unreachable → fails within 10 s with a clear message; it never hangs.
- Failure: a permission is missing → the run reports which one and points to the human checklist. It never prompts in a loop.

## Evidence required
- The `mac-qa-roundtrip` screenshot (read by the agent), the timings JSON, and the output of the rebuild, busy and locked scenarios.
- `docs/specs/mac-qa.md` covering:
  - the process that holds the grants and why;
  - the signing setup and bundle ids;
  - how grants were given;
  - what resets them;
  - the owner's driving rule;
  - the QA script format.

## Contract impact
New `docs/specs/mac-qa.md`; new `docs/qa/` script format (Markdown steps, each an action plus an expected observation); new `.claude/skills/mac-qa/`.

## Paths
- `spikes/mac-qa-probe/**`
- `tools/mac-qa/**`
- `docs/qa/**`
- `docs/specs/mac-qa.md`
- `Makefile`
- `.claude/skills/mac-qa/**`

## Protected paths allowed
- none

## New dependencies
- Prefer a small Swift helper for synthetic input and capture over third-party CLIs; name the choice in the design.

## Out of scope
- Hosted macOS CI (decided in the repo-skeleton slice).
- Any Conjure product code.

## Done when
- All scenarios pass from a fresh agent session using only the `mac-qa` skill.
- The human checklist (one-time grants, signing setup) is written and the owner has done it once.
- Expected size: ~350 lines (scripts, the Swift helper, the lock, docs).
