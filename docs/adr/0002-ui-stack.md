# 0002: UI stack, decided by a head-to-head spike on the Mac

- **Status:** proposed
- **Date:** 2026-11-10
- **Decided by:** spike evidence (`docs/briefs/stack-spike.md`), then the owner

## Context
The owner's ranking (2026-11-10): **the best macOS experience comes first, even if it is the only platform. Linux is wanted but secondary.** Tauri is ruled out by the owner. The candidates the owner named are Swift, or Rust with GPUI or NSH.

Conjure's UI is small but demanding:
- a panel that appears instantly **without taking focus** from the app the user is in;
- a text field with good input (IME, undo, selection);
- a ranked list that updates on every keystroke;
- an inbox of running and finished tasks with streamed agent output (Markdown, code blocks);
- a menu bar item;
- notifications.

The hard platform work is the same whatever the UI: Accessibility (selected text, window title, document path), synthetic paste, the global hotkey, permissions, and process supervision.

The owner's AI testing practice (ADR 0004) relies on headless UI tests, offscreen screenshots that agents read, and agent-run QA. Development happens on Linux. Agents reach the Mac over `ssh macbook`.

## Options considered

| Option | For | Against |
|---|---|---|
| **Swift: SwiftUI + AppKit** | The most native result: a non-activating `NSPanel`, `NSVisualEffectView`, `AXUIElement`, notifications and `MenuBarExtra` are direct calls. Offscreen rendering for agent-read screenshots exists on the Mac *(unverified: `ImageRenderer`, `NSView.cacheDisplay`)*. Several peers in the landscape scan are Swift (`docs/research/2026-11-landscape.md`) | macOS only: all UI tests and QA run on the Mac, over SSH. Streamed text in SwiftUI needs care (`NSTextView`). The owner's GPUI test tooling is not reused |
| **Rust + GPUI** | GPU-rendered and fast. Runs on Linux, so agents can also test the UI on the dev machine. The owner has deep experience: Freeboard/Owl, gpui-kit, headless `#[gpui_kit::test]` tests, offscreen board shots, a GO verdict with gates (`~/lab/gpui-spike/docs/owl-spec.md`). The pinned snapshot the owner uses (`gpui-pre` 0.3.11, `src/platform.rs`) documents `WindowOptions.focus` ("whether the window should be focused when created"), `WindowKind::PopUp` and `WindowBackgroundAppearance::Blurred` | Pre-1.0 with frequent breaking changes; pinned to a snapshot, not crates.io. Whether `focus: false` + `PopUp` gives a true non-activating panel on macOS is **unproven**. Custom-drawn, so not native-looking. Text input widgets come from gpui-kit, whose Textarea had problems in Owl; IME was untested there, not failed. The claim that macOS is Zed's most mature backend is *(unverified)*. Loungy, a GPUI launcher, is archived and used Swift for macOS APIs |
| **Hybrid: Swift/AppKit UI + Rust core** | The most native UI, with the agent runtime, supervisor, task store, ranker and evals in Rust, tested headless on Linux. Loungy ended up roughly in this shape | Two languages and two build systems; an FFI or sidecar boundary to design and test; the most moving parts for one developer |
| **Rust + NSH (Native Shell)** | Real AppKit views on the Mac and GTK 4 on Linux. The owner built nsh-pos on 0.4.0 | v0.4.0. Panel, global hotkey, tray and vibrancy are undocumented, so every hard part drops to `objc2`. A cross-platform abstraction for a Mac-first product |
| Tauri (v1's stack) | Known | Ruled out by the owner, 2026-11-10 |

Apple's on-device AI (text embeddings, an on-device model, App Intents for Spotlight and Shortcuts) is a **possible upside** for Swift or the hybrid. It is *(unverified against current Apple docs)* and does not count as evidence until checked.

## Decision
**Pending the stack spike.** The spike builds the same thin panel in **Swift** and **GPUI**. The hybrid is judged from the Swift result plus the Rust core's portability; it is not built separately. NSH is built only if both leave a gap that native AppKit-on-Linux would fill.

**Budgets, confirmed by the owner before the spike measures anything** (proposed values):

| Criterion | Class | Proposed budget | How it is measured |
|---|---|---|---|
| Hotkey to first paint, p50 / p95 | must | ≤ 16 / 30 ms | An external harness on the Mac, the same for both candidates: start = the time the harness posts the key-down; end = the first ScreenCaptureKit frame in which a pixel probe finds the panel |
| The target app stays frontmost and keeps keyboard focus | must | yes | The harness reads `NSWorkspace.frontmostApplication` before, during and after; typing after Escape lands in the target |
| Keystroke to updated results over 5,000 items, p95 | must | ≤ 16 ms | The same harness: key-down to the frame where the list changed |
| Idle memory after 10 shows | high | ≤ 100 MB | `phys_footprint` (from `footprint` or `vmmap --summary`) |
| Text input: IME (Japanese), undo, selection; VoiceOver reads the field and the focused row | high | all pass | Owner-assisted (needs an input source and VoiceOver turned on); evidence = screenshots + text read back through Accessibility |
| Look and feel next to Spotlight and Raycast | high | owner ranks | The owner tries each for 10 minutes |
| Streamed Markdown, 2,000 lines | medium | ≥ 60 fps, no visible stalls | Frame timing from the harness |
| Headless test + offscreen screenshot an agent can read | medium | works from a test run on the Mac | A test renders each panel state to a PNG |
| Runs on Linux | bonus | — | GPUI only |

**Scoring rule:**
1. A candidate that fails a "must" is out.
2. Among the rest, the "high" criteria decide. Look and feel is one high criterion, not a veto over the others.
3. Medium and bonus criteria only break ties.
4. If Swift wins, the agent loop runs over SSH; testability on Linux is not a reason to choose a weaker macOS experience.

## Consequences
To be written when accepted.

## Revisit when
The spike shows no candidate meets the "must" budgets, or GPUI's non-activating behaviour fails and can't be patched with `objc2`.

## Sources
- GPUI README, https://github.com/zed-industries/zed/tree/main/crates/gpui (opened 2026-11-10): pre-1.0, "there will often be breaking changes".
- `gpui-pre` 0.3.11 `src/platform.rs` in the local cargo registry (read 2026-11-10): `focus` (lines 2612, 2733), `WindowKind::PopUp` (2845), `WindowBackgroundAppearance::Blurred` (2914).
- crates.io `gpui` stale at 0.2.2: *(unverified; from search results, 2026-11-10)*.
- Loungy, https://github.com/MatthiasGrandl/Loungy (opened 2026-11-10): archived; used swift-rs for macOS APIs; no accessible text input.
- NSH, https://github.com/longbridge/nsh and https://nsh.dev (opened 2026-11-10): AppKit on macOS 14+, GTK 4 on Linux, pure-Rust apps possible, v0.4.0.
- Owl's Textarea and IME notes: `~/lab/gpui-spike/docs/owl-spec.md`, sections 0.1–0.3.
- Landscape: `docs/research/2026-11-landscape.md`.
