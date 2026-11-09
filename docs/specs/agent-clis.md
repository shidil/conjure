# Agent CLIs: `claude -p` and `codex exec` (contract note)

Checked: 2026-11-10

This note is the contract that Conjure slice briefs cite when they spawn a local coding agent
headless, stream its progress into the task store, and put the result in the inbox. Every claim
below comes from a page opened on 2026-11-10 (see Sources). Anything the docs did not say is
marked *(unverified)*. Version notes ("v2.1.302 or later") are copied from the docs; check the
installed CLI version at runtime rather than assuming.

Source tags used below: **[CC-H]** headless, **[CC-CLI]** CLI reference, **[CC-PM]** permission
modes, **[CC-AUTH]** authentication, **[CC-LOOP]** agent loop, **[CC-TS]** TypeScript SDK
reference, **[CC-STREAM]** streaming output, **[CC-SBX]** sandboxing, **[CX-NI]** Codex
non-interactive mode, **[CX-CMD]** Codex command reference, **[CX-SEC]** approvals and security,
**[CX-ENV]** environment variables, **[CX-AUTH]** auth, **[CX-CFG]** config reference,
**[CX-SDK]** Codex SDK page, **[CX-SRC]** Codex TypeScript SDK source on GitHub.

## 1. Starting a run

| Need | `claude -p` | `codex exec` |
|---|---|---|
| Prompt | `claude -p "<prompt>"`; stdin is also read and treated as piped data [CC-H] | `codex exec "<prompt>"`; `codex exec -` reads the whole prompt from stdin; prompt + piped stdin = instruction + context [CX-NI] |
| Working dir | No `--cwd` flag for `-p` in the CLI reference. Set the child process cwd. `--add-dir` adds extra dirs [CC-CLI]. The `system/init` event reports `cwd` [CC-TS] | `--cd, -C <path>` sets the workspace root [CX-CMD]. Must be a Git repo unless `--skip-git-repo-check` [CX-NI] |
| Model | `--model <alias or full name>`; `--fallback-model a,b` [CC-CLI] | `--model, -m` [CX-CMD] |
| Append to system prompt | `--append-system-prompt`, `--append-system-prompt-file`; replace with `--system-prompt[-file]` [CC-CLI] | No flag. Config key `developer_instructions` (string) exists [CX-CFG]; pass it with the generic `-c key=value` override [CX-CMD]. `model_instructions_file` replaces built-in instructions [CX-CFG] |
| Tool allowlist | `--allowedTools` (auto-approve, rule syntax like `Bash(git diff *)`); `--tools "Read,Grep"` restricts the built-in set, `""` disables all [CC-CLI] | No per-tool allowlist flag. Coarse control via `--sandbox` and config `features.*` toggles, e.g. `features.shell_tool` [CX-CFG] |
| Tool denylist | `--disallowedTools "WebFetch" "Bash(rm *)"`; `"mcp__*"` removes all MCP tools [CC-CLI] | `web_search = "disabled"` [CX-CFG]; no general denylist flag *(unverified that one exists elsewhere)* |
| Permission / sandbox | `--permission-mode default\|acceptEdits\|plan\|auto\|dontAsk\|bypassPermissions` (`manual` = `default`) [CC-CLI] | `--sandbox, -s read-only\|workspace-write\|danger-full-access`; default is read-only [CX-NI]. `-a on-request\|never` is a global flag [CX-CMD] |
| Unattended prompts | `--permission-prompts none` denies anything that would prompt (v2.1.259+) [CC-H] | `--approve-for-me` routes approvals to automatic review (workspace-write) [CX-CMD] |
| Max turns | `--max-turns N` (print mode only) [CC-CLI] | No flag and no config key [CX-CMD] [CX-CFG] |
| Budget | `--max-budget-usd 5.00`; client-side estimate, can overshoot by one response [CC-CLI] [CC-LOOP] | No cost budget. Only token-related config such as `model_auto_compact_token_limit` [CX-CFG] |
| Reproducible start | `--bare` skips hooks, skills, plugins, MCP, CLAUDE.md, auto memory [CC-H] | `--ignore-user-config`, `--ignore-rules` [CX-NI] |
| Don't persist session | `--no-session-persistence` [CC-CLI] | `--ephemeral` [CX-NI] |

Notes:

- `-p` runs start in Manual (`default`) mode from v2.1.302 when nothing sets a mode. Calls that
  need approval are denied unless an allow rule, hook or `--permission-prompt-tool` approves
  them [CC-PM]. Before v2.1.302 they could start in auto mode in some setups [CC-PM].
- `--full-auto` is no longer supported in Codex; use `--sandbox workspace-write` [CX-NI].
- The Codex TS SDK spawns `codex exec --experimental-json`, writes the prompt to **stdin**, and
  maps options to `--cd`, `--sandbox`, `--model`, `--output-schema`, `--add-dir`, and `--config`
  keys such as `approval_policy`, `sandbox_workspace_write.network_access`, `web_search` [CX-SRC].
  This is a good template for Conjure's own spawn code.

## 2. Output formats

### Claude: `--output-format text|json|stream-json` [CC-H]

`json` prints one object. Docs name `result`, `session_id`, `total_cost_usd`, a per-model cost
breakdown, usage, and `structured_output` [CC-H]. The SDK `SDKResultMessage` type [CC-TS] lists
the full field set; that the CLI `json` object is exactly this type is an inference *(unverified)*,
though [CC-H] says the last `stream-json` line is the `result` message.

Key result fields [CC-TS] [CC-LOOP]:

| Field | Meaning |
|---|---|
| `type: "result"`, `subtype` | `success`, `error_max_turns`, `error_max_budget_usd`, `error_during_execution`, `error_max_structured_output_retries` |
| `is_error` | boolean |
| `result` | final text; **only on `success`** |
| `errors: string[]` | only on error subtypes |
| `session_id` | for `--resume` |
| `total_cost_usd`, `usage`, `modelUsage` | `usage` = main loop only; `modelUsage` = whole tree incl. subagents |
| `num_turns`, `duration_ms`, `duration_api_ms` | timing |
| `stop_reason` | `end_turn`, `max_tokens`, `refusal`, or `null` after a crash |
| `permission_denials` | list of denied calls |
| `structured_output` | present only if `--json-schema` produced valid output |

`stream-json` needs `--verbose`; add `--include-partial-messages` for token deltas [CC-H] [CC-CLI].
One JSON object per line. Types a supervisor cares about:

| `type` / `subtype` | Use |
|---|---|
| `system` / `init` | first event (after any startup hook/plugin events). Fields: `session_id`, `cwd`, `model`, `tools`, `permissionMode`, `mcp_servers`, `mcp_server_errors`, `plugin_errors`, `apiKeySource`, `claude_code_version`, `capabilities` [CC-H] [CC-TS] |
| `assistant` | one content block per message at `.message.content` (text or `tool_use` with `name`); `parent_tool_use_id` is `null` for main thread, set for subagents [CC-LOOP] [CC-H] |
| `user` | tool results fed back to the model [CC-LOOP] |
| `stream_event` | raw API events (`message_start`, `content_block_start`, `content_block_delta` with `text_delta` / `input_json_delta`, `content_block_stop`, `message_delta`, `message_stop`); main session only [CC-STREAM] |
| `system` / `api_retry` | `attempt`, `max_retries`, `retry_delay_ms`, `error_status`, `error` (e.g. `authentication_failed`, `billing_error`, `rate_limit`, `overloaded`) [CC-H] |
| `system` / `permission_denied` | `tool_name`, `tool_use_id`, `message`, `decision_reason` [CC-TS] |
| `system` / `compact_boundary` | context was compacted [CC-LOOP] |
| `result` | last line; completion signal [CC-H]. A few trailing events (e.g. `prompt_suggestion`) can follow, so read to EOF [CC-LOOP] |

The docs show no literal JSON line for these events. Shapes come from the type definitions in
[CC-TS]. Minimal shape, built from those types (not quoted):

```json
{"type":"system","subtype":"init","session_id":"…","cwd":"/repo","model":"…","tools":["Read","Edit"],"permissionMode":"default"}
{"type":"assistant","session_id":"…","parent_tool_use_id":null,"message":{"content":[{"type":"tool_use","name":"Read","input":{}}]}}
{"type":"result","subtype":"success","is_error":false,"result":"Done.","session_id":"…","total_cost_usd":0.03,"num_turns":3}
```

### Codex: `--json` (alias `--experimental-json`) [CX-NI] [CX-CMD]

Without `--json`, progress goes to stderr and only the final agent message goes to stdout.
`-o, --output-last-message <path>` also writes the final message to a file [CX-NI].
With `--json`, stdout is JSONL. Verbatim sample from [CX-NI]:

```json
{"type":"thread.started","thread_id":"0199a213-81c0-7800-8aa1-bbab2a035a53"}
{"type":"turn.started"}
{"type":"item.started","item":{"id":"item_1","type":"command_execution","command":"bash -lc ls","status":"in_progress"}}
{"type":"item.completed","item":{"id":"item_3","type":"agent_message","text":"Repo contains docs, sdk, and examples directories."}}
{"type":"turn.completed","usage":{"input_tokens":24763,"cached_input_tokens":24448,"output_tokens":122,"reasoning_output_tokens":0}}
```

Events [CX-SRC]: `thread.started {thread_id}`, `turn.started {}`, `turn.completed {usage}`,
`turn.failed {error:{message}}`, `item.started|item.updated|item.completed {item}`,
`error {message}` (unrecoverable stream error). `usage` also has `cache_write_input_tokens` [CX-SRC].

Item types [CX-SRC]:

| `item.type` | Key fields |
|---|---|
| `agent_message` | `text` (JSON text when `--output-schema` is used) |
| `reasoning` | `text` (summary) |
| `command_execution` | `command`, `aggregated_output`, `exit_code?`, `status` (`in_progress`/`completed`/`failed`) |
| `file_change` | `changes[] {path, kind: add/delete/update}`, `status` |
| `mcp_tool_call` | `server`, `tool`, `arguments`, `result?`, `error?`, `status` |
| `web_search` | `query` |
| `todo_list` | `items[] {text, completed}` (plan updates) |
| `error` | `message` (non-fatal) |

Codex reports **tokens only, no cost**, in the stream [CX-NI] [CX-SRC].

## 3. Structured output and resume

| | Claude | Codex |
|---|---|---|
| Schema flag | `--json-schema '<inline JSON>'` with `--output-format json` [CC-H] | `--output-schema ./schema.json` (a **file path**) [CX-CMD] |
| Where it lands | `structured_output` field; absent if the run ended without valid output, so check before use [CC-H] | final `agent_message.text` / stdout / `-o` file [CX-NI] [CX-SRC] |
| Bad schema | exits with `Error: --json-schema is not a valid JSON Schema` [CC-H] | *(unverified)* |
| Validation failure | result subtype `error_max_structured_output_retries` [CC-LOOP] | *(unverified)* |
| Session id | `session_id` on `init` and `result` [CC-LOOP] | `thread_id` on `thread.started` [CX-NI] |
| Resume by id | `claude -p "<next>" --resume <id>`; works from any directory on the machine [CC-H] | `codex exec resume <SESSION_ID> ["<next>"]` [CX-CMD] |
| Resume latest | `--continue` (most recent in current dir) [CC-H] | `codex exec resume --last` (`--all` for any dir) [CX-CMD] |
| Fork | `--resume <id> --fork-session` [CC-CLI] | `codex exec fork <SESSION_ID> [PROMPT]` [CX-CMD] |
| Pre-set id | `--session-id <uuid>` [CC-CLI] | no equivalent found *(unverified)* |

Claude cost on resume is the whole conversation total, earlier runs included [CC-H]. Conjure
should store deltas, not sum the reported totals.

## 4. Exit codes, errors, auth, GUI launch

**Exit codes**

- Claude: 0 on success, non-zero on failure. Invalid flags go to stderr before the run. Failures
  inside the run (e.g. missing auth) are printed **as the result on stdout** [CC-H]. Error results
  exit non-zero [CC-LOOP]. SIGTERM gives exit 143 and no result for the interrupted turn; send
  SIGINT first to end the turn cleanly [CC-H]. Piped stdin over 10MB exits non-zero [CC-H].
- Codex: exit codes for `exec` are **not documented** [CX-NI] [CX-CMD]. A required MCP server
  that fails to start makes `exec` exit with an error [CX-NI]. The official TS SDK treats any
  non-zero exit or signal as an error and attaches buffered stderr [CX-SRC]. Treat
  `turn.failed`/`error` events as the real signal.

**Auth**

- Claude, normal `-p`: uses the same stored login as interactive. Precedence: cloud provider env
  → `ANTHROPIC_AUTH_TOKEN` → `ANTHROPIC_API_KEY` (in `-p` always used when present) →
  `apiKeyHelper` → `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`, one year) → Anthropic
  profiles → subscription `/login` [CC-AUTH]. macOS stores the login in the Keychain, falling back
  to `~/.claude/.credentials.json` [CC-AUTH]. `claude auth status` exits 0 if logged in, 1 if not,
  and prints `authMethod` and `configDirectory` [CC-CLI]. Good preflight check.
- **Claude `--bare` does not read OAuth, the Keychain, or `CLAUDE_CODE_OAUTH_TOKEN`.** It needs
  `ANTHROPIC_API_KEY` or `apiKeyHelper` [CC-H] [CC-AUTH]. So a subscription user cannot use bare
  mode.
- Codex: `exec` reuses saved CLI auth by default; `CODEX_API_KEY` works inline for `exec` [CX-NI].
  Credentials live in `$CODEX_HOME/auth.json` or the OS credential store
  (`cli_auth_credentials_store = file|keyring|auto|ephemeral`, default not stated) [CX-AUTH]
  [CX-CFG]. ChatGPT tokens refresh automatically [CX-AUTH]. `codex login status` exits 0 when
  logged in [CX-CMD].

**Launched from a GUI app (no login shell)**

- Neither doc says how the CLI behaves when spawned by a macOS GUI app with launchd's minimal
  `PATH` *(unverified)*. Conjure should resolve an absolute binary path and pass `HOME` and a sane
  `PATH` explicitly.
- Codex installs to `~/.local/bin` by default (`CODEX_INSTALL_DIR`), which a GUI `PATH` normally
  lacks [CX-ENV]. Codex reads config, auth, logs and sessions from `CODEX_HOME` (default
  `~/.codex`, must exist if set) [CX-ENV]. Subprocess env is shaped by
  `shell_environment_policy.*`; `experimental_use_profile` uses the user's shell profile [CX-CFG].
- Claude reads `~/.claude` (or `CLAUDE_CONFIG_DIR`, which also keys the Keychain entry) [CC-AUTH].
  Whether a GUI-spawned child can read the Keychain item without a prompt *(unverified)*.

## 5. Safety knobs for untrusted input

Conjure puts selected text and documents into prompts. Treat that text as hostile.

| Goal | Claude | Codex |
|---|---|---|
| Read-only run | `--permission-mode plan` keeps edit blocks in non-interactive runs [CC-PM]; or `--tools "Read,Grep,Glob"` + `--permission-mode dontAsk` [CC-CLI] | default `--sandbox read-only` [CX-NI] |
| No shell | `--tools` without `Bash`, or `--disallowedTools "Bash"` [CC-CLI] | `features.shell_tool = false` [CX-CFG] *(effect in exec unverified)* |
| No network | `--disallowedTools "WebFetch" "WebSearch"`; Bash network only limited via the opt-in sandbox (`sandbox.enabled`, empty `network.allowedDomains`); sandbox covers Bash only, not WebFetch [CC-SBX] | network is off by default in the sandbox; `sandbox_workspace_write.network_access` turns it on; set `web_search = "disabled"` (default is `cached`) [CX-SEC] [CX-CFG] |
| Nobody to approve | denied by default in `-p`; `--permission-prompts none` also removes `AskUserQuestion` and tells Claude not to retry [CC-H] | `-a never` [CX-SEC]; what `exec` does when approval is needed under `on-request` is not stated *(unverified)* |
| Repo-supplied config | **Without `--bare`, `-p` runs the repo's `.claude/settings.json` hooks and `.mcp.json` servers with no trust dialog** [CC-H] | `.git`, `.codex`, `.agents` are read-only in workspace-write [CX-SEC]; `--ignore-rules`, `--ignore-user-config` [CX-NI] |
| Never use | `bypassPermissions` / `--dangerously-skip-permissions` (containers only) [CC-PM] | `danger-full-access`, `--yolo` (isolated runners only) [CX-CMD] |

Other points: pass untrusted text via stdin, not argv; both CLIs read stdin [CC-H] [CX-NI].
Codex warns that prompt injection can make the agent fetch and follow untrusted instructions
[CX-SEC]. No mode in Claude auto-approves `AskUserQuestion` or critical `rm` paths [CC-PM].

## 6. Normalised TaskEvent mapping

| TaskEvent | `claude -p --output-format stream-json --verbose` | `codex exec --json` |
|---|---|---|
| `started` | `system/init` (`session_id`, `model`, `cwd`) | `thread.started` (`thread_id`), then `turn.started` |
| `progress(text)` | `assistant` text block; or `stream_event` `text_delta` with partial messages | `item.completed` `agent_message`/`reasoning`; `item.*` `todo_list` |
| `tool_use(name)` | `assistant` block `type:"tool_use"` → `name` | `item.started` `command_execution` (`command`), `mcp_tool_call` (`server`/`tool`), `file_change`, `web_search` |
| `needs_input` | **gap**: `-p` cannot ask. Closest: `system/permission_denied`, `permission_denials` on result | **gap**: no approval/elicitation event in the documented exec stream |
| `completed(result)` | `result` with `subtype:"success"` → `result` / `structured_output` | `turn.completed` + last `agent_message.text` (or `-o` file) |
| `failed(error)` | `result` with `is_error`/error subtype → `errors[]`; `system/api_retry` as warning; non-zero exit | `turn.failed.error.message`; `error.message`; non-zero exit; `item` `type:"error"` = non-fatal warning |
| `usage(tokens,cost)` | `result.usage`, `modelUsage`, `total_cost_usd` (estimate) | `turn.completed.usage` tokens only; **cost gap** |

## Cloud agents (later)

- **Cursor Cloud Agents API** (v1, public beta): `POST https://api.cursor.com/v1/agents` with a
  prompt and `repos[].url`; poll `GET /v1/agents/{id}/runs/{runId}` or stream `.../stream`;
  output is commits and optional PR (`autoCreatePR`). Webhooks not in v1 yet. [CUR]
- **GitHub Copilot cloud agent tasks API** (public preview): `POST /agents/repos/{owner}/{repo}/tasks`
  with `prompt`; states include `queued`, `in_progress`, `waiting_for_user`, `completed`,
  `failed`; user-to-server tokens only; output is a branch and PR. [GH]
- **Jules API** (`v1alpha`): `POST https://jules.googleapis.com/v1alpha/sessions` with
  `x-goog-api-key`; optional `requirePlanApproval` + `:approvePlan`; states include
  `AWAITING_PLAN_APPROVAL`; outputs include a PR. [JUL]

## Sources (all opened 2026-11-10)

- [CC-H] https://code.claude.com/docs/en/headless
- [CC-CLI] https://code.claude.com/docs/en/cli-reference
- [CC-PM] https://code.claude.com/docs/en/permission-modes
- [CC-AUTH] https://code.claude.com/docs/en/authentication
- [CC-LOOP] https://code.claude.com/docs/en/agent-sdk/agent-loop
- [CC-TS] https://code.claude.com/docs/en/agent-sdk/typescript
- [CC-STREAM] https://code.claude.com/docs/en/agent-sdk/streaming-output
- [CC-SBX] https://code.claude.com/docs/en/sandboxing
- [CX-NI] https://learn.chatgpt.com/docs/non-interactive-mode (and `.md` variant)
- [CX-CMD] https://learn.chatgpt.com/docs/developer-commands?surface=cli (redirect target of
  https://developers.openai.com/codex/developer-commands?surface=cli)
- [CX-SEC] https://learn.chatgpt.com/docs/agent-approvals-security.md
- [CX-ENV] https://learn.chatgpt.com/docs/config-file/environment-variables.md
- [CX-AUTH] https://learn.chatgpt.com/docs/auth.md
- [CX-CFG] https://learn.chatgpt.com/docs/config-file/config-reference.md
- [CX-SDK] https://learn.chatgpt.com/docs/codex-sdk.md
- [CX-SRC] https://raw.githubusercontent.com/openai/codex/main/sdk/typescript/src/events.ts,
  https://raw.githubusercontent.com/openai/codex/main/sdk/typescript/src/items.ts,
  https://raw.githubusercontent.com/openai/codex/main/sdk/typescript/src/exec.ts
- [CUR] https://cursor.com/docs/cloud-agent/api/endpoints
- [GH] https://docs.github.com/en/copilot/how-tos/use-copilot-agents/cloud-agent/use-cloud-agent-via-the-api
- [JUL] https://jules.google/docs/api/reference/sessions/
- Index used to find Codex pages: https://learn.chatgpt.com/llms.txt
