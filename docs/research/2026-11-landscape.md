# Launcher and AI-workflow landscape, November 2026

*Gathered 2026-11-09 by research agents, who reported opening each page listed under Sources. Star counts and dates came from the GitHub API on that day. Items the agents flagged as self-reported or not opened are marked. This is evidence for `PLAN.md` and the ADRs; re-check it every quarter.*

## New launchers named by the owner

| App | Stack, platform | Stars (2026-11-09) | AI depth | Adaptive | Speed claim |
|---|---|---|---|---|---|
| [Asyar](https://github.com/Xoshbin/asyar) | Tauri 2 + Rust + Svelte; Mac, Win, Linux (X11) | 986 | Custom agents with SQLite threads; "silent" in-place AI commands; 8 built-in tools; MCP client importing Claude Desktop/Cursor/Zed configs; secret redaction | none | Self-benchmarked on M4 Max: 13.9 ms hotkey to window (Raycast 22.2), 585 ms cold start, 419 MB idle |
| [Tinycast](https://tinycast.dev/) | Swift 6 + SwiftUI, no deps; macOS 26+ | 9.3k | Chat through installed agent CLIs (Claude, Codex, Cursor, OpenCode, Grok) with their sign-in; MCP servers per chat; Quick Actions on selection | none | "less than 100 MB" (vendor claim) |
| [Floe](https://github.com/Thaw-app/Floe) | Swift; macOS 26+ | 191 | "ask" Q&A; shells out to `claude`, `codex`, `opencode`, `pi`; no MCP | none | none |
| [SuperCmd](https://github.com/SuperCmdLabs/SuperCmd) | Electron + React, Swift helpers; Mac | 3.2k (last push 2026-07-11) | Chat, inline "AI cursor prompt", Supermemory, local dictation | memory only | none |
| [Vicinae](https://github.com/vicinaehq/vicinae) | C++ + Qt/QML; Linux, Mac, Win | 10.6k | v0.30: quick chat, first tool calls; no MCP | none | none |
| [Tuna](https://tunaformac.com/) | Native Swift, closed; macOS 15+; $49 Pro | — | One-shot Markdown prompts with `{{input}}` | learns query → result, inherited by longer queries | none |
| [Glint](https://github.com/dyascj/glint) | Rust + egui; Mac | 1 | none | learned ranking | none |
| [Lodestar](https://github.com/leoAnimesh/lodestar) | Swift + SwiftUI; Mac | 4 | none | app frequency | none |

Patterns:
- AI stops at chat, one-shot commands and MCP tool calls.
- No launcher delegates long-running work across vendors with one inbox, and none proposes workflows from repeats.
- Raycast extension compatibility is common.
- Only Asyar publishes speed numbers.

Ideas worth borrowing:
- **Tuna:** the Subject → Action → Target grammar and `⌥.` repeat.
- **Tinycast:** agent CLIs used as providers.
- **Floe:** checkpoints, receipts with undo, and a per-extension log of what each extension touched.
- **Asyar:** MCP config import.

## Incumbents
- **Raycast** ([v2.3](https://www.raycast.com/changelog/macos/2-3), 2026-09-11): agents that plan multistep tasks, run code, check results and pause to ask; Projects with memory; Automations (scheduled prompts that run in the background). v2.11 (2026-11-04) added dictation with focused-app context ([changelog](https://www.raycast.com/changelog)).
- **macOS Spotlight**: macOS 26 runs App Intents actions and suggests routine-based actions ([Apple](https://www.apple.com/newsroom/2025/06/macos-tahoe-26-makes-the-mac-more-capable-productive-and-intelligent-than-ever/)). In macOS 27, Siri reads the screen and files ([TechCrunch](https://techcrunch.com/2026/09/14/macos-27-new-siri-takes-on-ai-productivity-apps/)).
- **ChatGPT app**: Codex became the ChatGPT app on 2026-07-09, a roughly 1.5 GB Electron bundle ([Daring Fireball](https://daringfireball.net/linked/2026/07/09/todays-the-day-openai-fucked-up-the-chatgpt-mac-app)). OpenAI bought Sky ([CNBC](https://www.cnbc.com/2025/10/23/openai-buys-ai-startup-software-applications-incorporated.html)).
- **Claude desktop** Quick Entry attaches a screenshot or window ([support](https://support.claude.com/en/articles/12626668-use-quick-entry-with-claude-desktop-on-mac)).
- **Alfred 5.7**: no AI features found (search results only, *not opened*).

## Memory and screen capture
- Meta bought Rewind/Limitless and switched off its capture on 2025-12-19 ([The Rundown](https://www.therundown.ai/tools/rewind)).
- Windows Recall shipped an unencrypted database; it is now opt-in, and blocked by Signal, Brave and AdGuard ([Wikipedia](https://en.wikipedia.org/wiki/Windows_Recall)).
- screenpipe is now source-available, with analytics on by default ([GitHub](https://github.com/screenpipe/screenpipe)).

## Prompts moved into agents
- Claude Code merged custom commands into [skills](https://code.claude.com/docs/en/skills).
- Codex [deprecated custom prompts](https://learn.chatgpt.com/docs/custom-prompts) in favour of skills.
- Six or more indie Mac apps do hotkey, fuzzy search and paste ([Promptheus list](https://promptheus.productivitymacapps.com/), [RocketPrompt](https://rocketprompt.app/); vendor pages).

## Delegation targets
See `docs/specs/agent-clis.md` (checked 2026-11-10) for `claude -p` and `codex exec`, and its "Cloud agents" section for Cursor, Copilot and Jules.
