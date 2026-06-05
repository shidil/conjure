# Changelog

All notable changes to **Conjure** are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/);
this project aims for [Semantic Versioning](https://semver.org/).

## [1.1.0] - 2026-06-05

Dogfood-week polish for the personal launcher: the three v1 hard-codes
become a TOML config, plus a menu-bar tray and an auto-poll for the
Accessibility grant.

### Added

- **User config** at `~/.config/conjure/config.toml` (XDG-resolved). A
  missing file or absent field falls back to the v1 default — Conjure
  keeps working with zero configuration.
- **Configurable global hotkey** via `[hotkey] modifiers/key`. Unknown
  tokens fall back to `Cmd+Shift+Space` so a typo can never brick the
  launcher.
- **Configurable storage path** via `[storage] prompts_path`. Tilde is
  expanded; the change applies on next launch.
- **Configurable focus-settle delay** via `[advanced] focus_settle_ms`
  (hidden under an Advanced disclosure in the settings UI). The timing
  harness still gates against the 150 ms default — config feeds
  production only, not the latency contract.
- **Menu-bar tray icon** with Settings / Open library folder / Quit.
- **Settings window** (opened from the tray) editing hotkey, library
  path, and focus-settle. Live-applies hotkey + focus-settle; storage
  path changes surface a "restart to apply" hint.
- **Accessibility-grant auto-poll**: the onboarding window now
  self-dismisses the moment the grant lands. The "I've enabled it"
  button is kept as a fallback.

### Changed

- `paste_text` takes the focus-settle `Duration` as an argument instead
  of referencing a hard-coded const; the const is renamed
  `FOCUS_SETTLE → DEFAULT_FOCUS_SETTLE` and remains the harness gate.
- Hotkey registration and the handler's equality check now both read a
  single `AppState.shortcut` so live re-register from Settings actually
  fires the handler against the new key.

## [1.0.0] - 2026-06-04

First public release of **Conjure**, a Spotlight-style prompt launcher
for macOS.

### Added

- Global `Cmd+Shift+Space` hotkey that opens a small overlay from any app.
- Fuzzy search over markdown prompts in `~/.prompts/**/*.md`.
- Prompt selection that pastes at the cursor in the app that was focused before
  the overlay opened.
- Clipboard preservation around paste, so your previous clipboard content is
  restored after the prompt is inserted.
- YAML frontmatter support for prompt titles, tags, and app-managed
  `last_used` ordering.
- Hot reload for the prompt folder, so new or edited markdown files appear
  without restarting the app.
- First-run onboarding for macOS Accessibility permission, which is required for
  the app to paste into other applications.
- First-run example prompts when `~/.prompts/` is empty.
- Optional Login Items support through macOS System Settings, so the app can
  start automatically after login.
- A fast paste path designed to feel instant in day-to-day use.

### Notes

- macOS only. Linux and Windows are not supported in this release.
- The app is ad-hoc signed and not notarized, so Gatekeeper may require
  right-clicking the app and choosing Open the first time you launch it.
- Future releases may add workflow-style actions, variables, sync, configurable
  hotkeys, and broader platform support. See [docs/ROADMAP.md](docs/ROADMAP.md)
  for current ideas.

[1.1.0]: https://github.com/shidil/conjure/releases/tag/v1.1.0
[1.0.0]: https://github.com/shidil/conjure/releases/tag/v1.0.0
