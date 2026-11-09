# stack-spike

**Milestone:** Foundations · **Tier:** 2 (decides ADR 0002) · **Platforms:** mac (Linux noted for GPUI)

## Intent
Decide the UI stack with evidence, not opinion. Build the same thin panel twice, in **Swift (SwiftUI + AppKit)** and in **Rust + GPUI**, and measure both on the MacBook with the remote-Mac gate. The owner's rule (ADR 0002): the best macOS experience wins, and Linux and test ergonomics only break ties. The code is throwaway. The deliverable is the measurements, screenshots, and an ADR 0002 amendment with a recommendation.

**Preconditions:**
- The owner has confirmed the budgets in ADR 0002. Budgets set after measuring would fit the winner.
- remote-mac-gate is done.
- This spike follows the spike rules in `docs/SDLC.md` §4.

**Measurement:** both candidates are measured by the same external harness, as defined in ADR 0002's table (key-down posted → first ScreenCaptureKit frame with the panel; `phys_footprint`). Numbers from inside each app don't count, because they are not comparable.

**GPUI starting point:** `WindowOptions { focus: false, kind: WindowKind::PopUp, window_background: WindowBackgroundAppearance::Blurred }` in the owner's pinned `gpui-pre` snapshot. Whether this is a true non-activating panel is exactly what `panel-keeps-frontmost` tests. If it fails, try an `objc2` patch to an `NSPanel` with the non-activating style, and record both results.

## The thin panel (same in both)
1. A global hotkey shows a panel centred on the active screen, **without taking focus** from the app you were in.
2. A text field plus a list of 5,000 fake actions, fuzzy-filtered on every keystroke, ranked, with arrow keys and Enter.
3. A second view, "inbox", that streams 2,000 lines of Markdown (with code blocks) from a fake source at about 200 lines per second.
4. Escape hides the panel; the previous app is still frontmost and still has keyboard focus.
5. Vibrancy or blur behind the panel, light and dark.

## Invariants touched
- AGENTS.md 8 (performance budgets): this slice proposes the budgets' final values.

## Acceptance scenarios
Run with the same QA script (`docs/qa/stack-spike.md`) for each candidate:
- `panel-first-paint`: 50 hotkey presses → hotkey-to-first-paint p50/p95 reported (budget ≤ 16 / 30 ms).
- `panel-keeps-frontmost`: with TextEdit frontmost, show the panel → the harness reports TextEdit as frontmost before, during and after; typing after Escape lands in TextEdit.
- `filter-latency`: type 10 characters over 5,000 items → keystroke-to-updated-list p95 (budget ≤ 16 ms).
- `idle-memory`: after 10 shows → resident memory (budget ≤ 100 MB).
- `text-input` (**owner-assisted**: needs a Japanese input source and VoiceOver turned on, which agents may not change over SSH): IME composition, undo, selection, and VoiceOver reading the field and the focused row. Pass or fail per item. Evidence: screenshots, the field's value read back through Accessibility, and the VoiceOver caption panel.
- `stream-render`: the inbox stream → dropped frames reported (target ≥ 60 fps).
- `headless-shot`: a headless test renders the panel offscreen to a PNG that the agent reads. Report on which OS it works.
- Linux (GPUI only, bonus): the panel runs on the dev machine; note what breaks.

## Evidence required
- For each candidate: the screenshots (light and dark, results, inbox), read by the agent; a timings table; the memory figure; the IME and VoiceOver results.
- The owner tries both for 10 minutes and ranks the look and feel. This is a human checklist item and counts as one "high" criterion under ADR 0002's scoring rule, not as a veto.
- A note on the hybrid option (Swift UI + Rust core): what the Swift result implies for it, and how much of the core would be Rust.

## Contract impact
Amends `docs/adr/0002-ui-stack.md` with a dated `## Amendment: spike results` and a recommendation. The owner accepts or rejects it.

## Paths
- `spikes/stack-swift/**`
- `spikes/stack-gpui/**`
- `docs/qa/stack-spike.md`
- `docs/adr/0002-ui-stack.md`
- `docs/specs/macos-panel.md`

## Protected paths allowed
- `docs/adr/0002-ui-stack.md` (amendment section only)

## New dependencies
- Swift: none beyond the SDK, or one hotkey package if justified.
- GPUI: pin a Zed release tag or the gpui-kit snapshot the owner's Freeboard work uses (see `~/lab/gpui-spike/Cargo.toml`); `objc2` for the panel if GPUI lacks it.

## Out of scope
- NSH (only if both candidates leave a gap that native AppKit-on-Linux would fill).
- Context capture, agents, persistence.

## Done when
- Both candidates have run every scenario on the Mac with evidence attached, or a scenario is recorded as "cannot be built" with the reason.
- The ADR 0002 amendment is written; the owner decides.
- Expected size: ~600 lines across two throwaway spikes. That is over the usual 400 because it is two independent prototypes; each one stays under 400.
