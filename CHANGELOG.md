# Changelog

All notable changes to **prompt-launcher** are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/);
this project aims for [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-06-04

First public release of **prompt-launcher**, a Spotlight-style prompt launcher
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

[1.0.0]: https://github.com/sdlio/prompt-launcher/releases/tag/v1.0.0
