<div align="center">

<img src="docs/conjure-icon.svg" alt="Conjure" width="120" height="120" />

# Conjure

### Cast a task. Get it back done.

</div>

**Conjure is being rebuilt (November 2026).** It is becoming a macOS launcher for AI workflows. You press a hotkey, and what you're looking at (a selection, a file, a repo) becomes the subject. You pick an action, and an agent you already use (`claude`, `codex`) runs it in the background. The result comes back to one inbox. Conjure learns which actions you repeat and makes them one key.

There is no product code yet. The project is in its Foundations phase: spikes that decide the UI stack and prove the delegation loop.

- What and why: [`PLAN.md`](PLAN.md)
- How it's built (AI-first slice loop, AI testing): [`docs/SDLC.md`](docs/SDLC.md)
- Decisions: [`docs/adr/`](docs/adr/README.md)
- Current work: [`docs/briefs/`](docs/briefs/README.md)
- For agents: [`AGENTS.md`](AGENTS.md)

The previous Conjure, a hotkey prompt-paste launcher built on Tauri (v1.0.0, June 2026), is archived at the git tag `v1-tauri`.

## License

MIT. See [LICENSE](LICENSE).
