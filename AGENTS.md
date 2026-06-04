# Agent house rules for prompt-launcher

## Authoritative sources

- **Architecture map:** `docs/ARCHITECTURE.md` (in-repo, canonical) — high-level crate boundaries, the dispatch seam, the paste flow, and a "where things live" index. Read this first to orient before touching code; keep it current when you change a crate boundary or the dispatch/paste flow.
- **Implementation plan:** `docs/plans/v1.md` (in-repo, canonical). Also mirrored at `~/.hermes/plans/2026-05-26-prompt-launcher-v1.md` on the controller machine where this was greenlit.
- **Visual design spec:** `docs/DESIGN.md` (in-repo, canonical) — Google DESIGN.md format. Tokens, components, contrast rules. Reference HTML at `~/code/prompt-launcher-design/Prompt Launcher Overlay.html` (controller machine) is a tweakable visual proof; the spec file is the binding contract. Phase 4 UI work MUST consume `docs/DESIGN.md`. Lint with `npx -y @google/design.md lint docs/DESIGN.md` after any change; CI gate is "zero warnings" because WCAG warnings are the load-bearing reason this file exists.
- **Dossier:** `~/.hermes/ideas/research/007-prompt-library-launcher.md` (controller machine only — paste into your agent's context if needed).
- **Spike README:** `~/spikes/prompt-launcher-core/001-hotkey-paste-loop/README.md` (lives on shidil's macOS dev box; a mirror also exists on the controller machine).
- **Backlog entry:** `~/.hermes/ideas/backlog.md` #007 YAML (controller machine — contains `stack_choice`, `macos_integration_shape`, `known_gotcha:` fields).

Read `docs/plans/v1.md` before touching code; the spike's `known_gotcha:` items are reproduced both in that plan and below ("Locked-in spike findings"). The plan is the canonical reference for phase shape, task structure, and verification gates.

## House rules

1. **TDD always.** Every code-producing task starts with a failing test, then minimal impl. The `test-driven-development` skill applies.
2. **macOS-only v1.** Don't add cross-platform abstractions speculatively. The `PromptAction` and `PromptStore` traits exist as v2 seams; don't expand them.
3. **Mandatory `.app` bundling.** Local dev runs `cargo tauri build && codesign --force --deep --sign - target/release/bundle/macos/prompt-launcher.app`. Bare-binary `cargo run` is **not** supported — synthetic Cmd+V silently fails on Sonoma+ from unbundled binaries.
4. **Conventional commits.** All commit messages must use Conventional Commits format (`type(scope): summary` or `type: summary`). For phase work, use the phase scope: `feat(phase-N): <thing>` or `fix(phase-N): <thing>`. One task → one commit. Phase 0 scaffolding is one bulk commit.
5. **No re-litigating dossier decisions.** Crate choices (`tauri`, `nucleo`, `arboard`, `enigo`, `objc2-app-kit`) are locked by spike + dossier. If you want to swap, raise it as a question — don't unilaterally rewrite.
6. **Wedge discipline.** v1 is "global hotkey → fuzzy search → paste." Anything outside that wedge (variables, per-app routing, agent workflows, Linux) is v2. The forward-compat seams (`PromptAction` trait + `Context` struct + `PromptStore` trait) exist precisely so v2 doesn't need a v1 rewrite — use them; don't expand them.
7. **Never modify `~/.prompts/` files outside the explicit `touch(id)` last-used update.** Users own their prompt library; the app touches `last_used` and that's it.
8. **Git identity.** This repo's build container has no global git config, so default commits land as `hermes-agent <agent@local>`. Always commit with `git -c user.name="shidil" -c user.email="shidil@live.com" commit ...`. If a commit lands with the wrong author, amend with `git commit --amend --reset-author --no-edit` while still local.

## Locked-in spike findings (do not re-discover)

- `objc2-app-kit` 0.2 features must include `"libc"` to expose `processIdentifier()`/`runningApplicationWithProcessIdentifier()`.
- `tauri` needs `features = ["macos-private-api"]` for transparent windows.
- `enigo` 0.2: use `Key::Other(9)` (kVK_ANSI_V), **never** `Key::Unicode('v')` (SIGTRAP when Cmd held).
- `NSApplicationActivateIgnoringOtherApps` = `1 << 1`; define manually because 0.2's binding is inconsistent.
- `ActivationPolicy::Accessory` is essential — without it the focus-return illusion breaks.
- Focus-settle delay is 150ms (empirically tuned); 30–60ms produces misses.
- Clipboard restore delay after paste is 200ms.
- **Accessibility registration (Phase 6 finding):** `AXIsProcessTrusted()` reads the grant *silently* — it never registers the app into System Settings ▸ Privacy & Security ▸ Accessibility. On a fresh install the app is therefore absent from that list, so deep-linking to the pane lands the user on an empty list with no way to enable the permission. The ONLY path that registers the app is `AXIsProcessTrustedWithOptions` with `kAXTrustedCheckOptionPrompt=true` (the prompting variant), which shows the native system dialog AND adds the app to the list. Keep both: the silent `is_accessibility_granted()` for re-checks, and `prompt_accessibility_grant()` for the registration path. Do NOT "simplify" back to silent-check + an `open`-crate deep-link — it's a dead end on first run.
- **Tauri 2 capability/ACL gate:** core window commands called from the webview (e.g. `getCurrentWindow().hide()`) are denied when no `capabilities/` set is configured, and the rejected promise surfaces as a misleading error. Route window operations through Rust commands (as `hide_overlay` / `recheck_accessibility` do) instead of adding a capability set.
- **`cargo-tauri` version lockstep:** cargo-tauri hard-fails its preflight if the Rust `tauri` crate and `@tauri-apps/api` differ in minor version. They release in lockstep in Tauri 2 — keep them aligned (e.g. both 2.11.x) or the mandatory `.app` bundle won't build.

## Out-of-scope for v1 (do not implement)

- Linux, X11, Wayland.
- Windows.
- Handlebars-style variables (`{{filename}}`, `{{selection}}`).
- Per-app routing (auto-pick Claude prompts when Claude Code is focused).
- Multi-step prompts.
- Agent action kind (Smithers integration). The trait seam is now BUILT and wired (Phase 8): `PromptAction` + `Context` in `app-core`, `PasteAction` + `kind`-based dispatch in `app-tauri/src/commands.rs::select_prompt`. v2 adds an `AgentAction` impl + a `"agent"` match arm — **don't** add that impl in v1. A stub `AgentAction` exists only in the seam proofs (`crates/app-core/tests/seam.rs`, `app-tauri/examples/v2_seam_proof.rs`); never in `app-core` or the dispatch.
- Sync (git, dedicated service, anything beyond `~/.prompts/`).
- Configurable hotkey, configurable focus-settle delay, configurable storage path. All v1.x.
