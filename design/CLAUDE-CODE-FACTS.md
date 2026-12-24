# Claude Code integration facts (docs read 2026-12-23, local CLI 2.1.336)
Docs base: https://code.claude.com/docs/en/

**Auth and terms (legal-and-compliance.md, agent-sdk/overview.md). Not legal advice.**
- Allowed: an end user signing in to the *unmodified* Claude Code binary with their own subscription. So the app spawns the user's installed `claude`; the user signs in through Anthropic's own flow.
- Not allowed: offering Claude.ai login in the app; reading, storing or relaying credentials or tokens; reselling or paying for users' usage; modifying the binary; Agent SDK on a subscription without approval.
- Not allowed in a product name: "Claude Code". Plain text such as "runs Claude Code" is fine.
- Get written confirmation from Anthropic before distributing beyond personal use.

**Driving it**
- `claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages`. Multi-turn stdin is supported; the message shape appears only in SDK examples: `{"type":"user","message":{"role":"user","content":...},"parent_tool_use_id":null}`.
- SIGINT ends a turn. The SDK's control_request/control_response protocol has no public spec: do not depend on it.
- New session: `--session-id <uuid>`. Continue: `--resume <id>`. Fork: `--resume <old> --fork-session --session-id <new>`. `--session-id` together with `--resume` or `--continue` is rejected unless `--fork-session` is given. Fork is useful for exploring two options from the same context.
- A resumed or forked session reuses its recorded system prompt until compaction. Send new instructions as a message. Pass the first ones with `--append-system-prompt-file`.
- Memory files: `--setting-sources user` skips project settings, project CLAUDE.md and `.mcp.json`, but still loads `~/.claude/CLAUDE.md` and its rules. Auto memory loads whatever the sources. `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` stops all of them (env-vars.md).
- Deep link: `claude-cli://open?cwd=<absolute path>&q=<encoded text>`, 5,000 characters, filled in but not submitted. It opens the most recently used of iTerm2, Ghostty, kitty, Alacritty, WezTerm and Terminal.app. The handler is registered only after a message is sent in an interactive session (deep-links.md).
- Transcript files under ~/.claude/projects are explicitly an unstable internal format: never parse them.
- `--json-schema` with `--output-format json` returns `structured_output`, which can be absent. Always check.

**Permissions**
- Modes: manual (default), acceptEdits, plan, auto, dontAsk, bypassPermissions. In `-p`, a call needing approval is denied unless a hook or permission-prompt tool approves it.
- Plan mode is NOT strictly read-only: shell commands in it can change files. For real read-only, restrict with `--tools` (e.g. Read, Grep, Glob) or dontAsk plus an allowlist.
- `--tools ""` turns off built-in tools but not MCP tools, and `EndConversation` stays while any other tool remains. Do not treat it as unexpected.
- `--allowedTools "mcp__<server>__*"` works with a literal server name.
- PreToolUse / PermissionRequest hooks can gate calls. `--permission-prompt-tool` is documented, and local `--help` mentions it only under `--permission-prompts`: spike before relying on it.
- AskUserQuestion is unavailable in subagents, and its answer path is documented only for the SDK. A host MCP tool can serve the same purpose.
- Without `--bare`, `-p` runs project hooks and .mcp.json servers even in untrusted folders: the app must gate on trust first.
- `--bare` starts faster but never reads the subscription login (API key only), and skips CLAUDE.md, hooks and MCP discovery. Docs say it "will become the default for -p in a future release": a risk to track.

**Custom tools**: a Rust or Swift host runs its own MCP server (stdio or http) passed with `--mcp-config`, optionally `--strict-mcp-config`. In-process SDK tools are unavailable to it. `--strict-mcp-config` can still load the built-in `claude-artifacts` server. `CLAUDE_CODE_DISABLE_ARTIFACT=1` turns artifacts off.

**Hooks**: 35 events incl. SessionStart, PreToolUse, PermissionRequest, PostToolUse, Notification, SubagentStart/Stop, Stop, Interrupt, TaskCreated/Completed, SessionEnd. `--include-hook-events` streams them. `--settings '{"disableAllHooks": true}'` turns them off for one run and beats project settings. Hooks from managed settings still run.

**Agents**: `--agents <json>` defines subagents with tools, model, permissionMode, isolation. `--worktree` makes a git worktree.

**Usage**: results carry `usage`, `modelUsage`, `total_cost_usd` (client estimate, not billing). `--max-budget-usd` is print-mode only. `rate_limit_event`, with `status` and `resetsAt`, is documented (agent-sdk/typescript.md) and present in the 2.1.336 binary. It has not been observed in a live run.

**Sandbox**: Claude Code's sandbox covers Bash and its children on macOS (Seatbelt) and Linux, not Read/Edit/Write. The docs say it is not a security boundary.

**Startup latency**: no published figures. Measure it in a spike.

# Facts for built-in agents, remote control, verification and memory (docs read 2026-12-24, CLI 2.1.336)

**Host-answered approvals, non-SDK host, `-p`**
- Documented path 1: a `PermissionRequest` hook (command or http) returns `hookSpecificOutput.decision.behavior: allow|deny` with optional `updatedInput`, `message`, `interrupt`. Default timeout for command/http hooks is 600 s and can be set. On timeout the output is discarded; check that nothing is approved by default.
- Documented path 2: a `PreToolUse` hook returns `permissionDecision: "defer"`. The turn ends with `stop_reason: "tool_deferred"` and `deferred_tool_use {id,name,input}`. The host collects an answer for as long as it likes, then runs `claude -p --resume <id>`; the hook fires again and returns allow or deny. Survives app restarts. Only the first deferred call stays pending.
- `--permission-prompt-tool` is documented but unlisted in 2.1.336 help; schema unverified. AskUserQuestion has no documented answer path outside the SDK; a host MCP tool can do the job.

**Steering and durability**
- With `--input-format stream-json`, a message sent mid-turn reaches Claude after current tool calls finish. SIGINT ends a turn; SIGTERM leaves it unfinished. `--resume` restores a conversation after a crash.
- `claude --bg` runs under Claude Code's own supervisor and survives the parent app. State: `claude agents --json --all` gives working|blocked|done|failed|stopped. Also attach, logs, stop, respawn, rm. No documented way to send a message to a running bg session except attach or its panel. bg sessions edit in a WORKTREE by default; `worktree.bgIsolation: "none"` turns that off.
- Embedding the real interactive TUI in a terminal view: nothing found that forbids it; no guidance either. libghostty-vt reached a stable 1.0 C ABI in November 2026 (secondary sources).

**Official Remote Control** (remote-control.md)
- For INTERACTIVE sessions (`claude --remote-control [name]`, `/rc`) and server mode (`claude remote-control`). Not documented for `-p`/stream-json.
- Outbound HTTPS only, never opens inbound ports; traffic goes through the Anthropic API over TLS with short-lived scoped credentials. Pro, Max, Ultra, Team, Enterprise; no API keys. Optional Trusted Devices (passkey/biometric). The transcript is held by Anthropic while connected (secondary source).
- From the official Claude app: send messages, attach images, watch subagents, approve and answer (push notifications), stop tasks, switch model.
- Not documented whether a third-party app may launch sessions with it. The user's own unmodified binary is what runs. Ask Anthropic.

**Parallel sessions in one checkout**: the docs recommend worktrees, otherwise giving each session different files. No documented locking or stale-file check. The host must prevent collisions itself.

**Checkpoints**: only Claude's file-editing tools are tracked, not Bash; host-callable rewind in `-p` is not documented. The host needs its own snapshot for undo.

**Verification**: `/goal <condition>` works in `-p`; a small model judges after each turn, but calls no tools and sees only what Claude surfaced. A `Stop` hook returning `{"decision":"block","reason":"..."}` stops Claude from finishing until a check passes: deterministic, host-controlled. `--json-schema` suits a separate verifier run.

**Memory**: auto memory lives in `~/.claude/projects/<project>/memory/` (`MEMORY.md` index, first 200 lines or 25 KB loaded; topic files on demand), plain editable markdown. `autoMemoryDirectory` relocates it; `autoMemoryEnabled: false` or CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 turns it off. No documented automatic consolidation. CLAUDE.md target is under 200 lines; `.claude/rules/` supports `paths:` globs.

**Terms**: no change. The user's own unmodified, signed-in binary; no credential handling; no resale. Written confirmation before distribution.

**Hooks, more (hooks.md, read 2026-12-24)**
- Command and http hooks fail OPEN by default: a crash, a timeout or an unreachable server lets the action proceed. `"onFailure": "block"` (2.1.295 or later) makes them fail closed on PreToolUse and PermissionRequest. It has no effect on Stop.
- Several PreToolUse hooks: precedence is deny, defer, ask, allow.
- Stop hooks: after 8 continuations in a row Claude Code ends the turn anyway. The count resets on each tool call. `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises it.
- Remote Control stores the session transcript on Anthropic servers while connected (remote-control.md, primary source).

**Permission mode when driven (permission-modes.md, checked 2026-12-24)**
- With no `defaultMode` in settings, a terminal session starts in `auto` where available, but `-p` starts in Manual (2.1.302 or later). The user's settings.json has no `defaultMode`. So a host must work out the terminal's mode and pass `--permission-mode` itself.
- `--resume` with `-p` does not restore the mode (except plan). Pass it every time.
- `-p` never asks for workspace trust, but project allow rules need it. Trust covers a repo's worktrees. `CLAUDE.local.md` is absent from new worktrees unless copied.
- In `auto`, `-p` works when the mode is passed explicitly and the model supports it.

**Hooks when driven**
- Default timeout is 600 s for command and http hooks and can be set. No maximum is documented.
- A PermissionRequest hook can write a rule to user settings with `updatedPermissions`.
- A host that keeps stdin open does not need a Stop hook: let the turn end, then send the next message.
- `.worktreeinclude` is Claude Code's convention, not git's.

**Sandbox runtime**: Anthropic publishes the sandbox used by Claude Code as a separate tool (`srt`, "Beta Research Preview"). It can wrap any command. On macOS it uses `sandbox-exec`, which Apple has deprecated.
- Checked live with 2.1.336: `--permission-prompt-tool stdio` adds AskUserQuestion to `-p`, and a PreToolUse hook can answer it through `updatedInput.answers`. An enterprise policy can block servers from `--mcp-config`; Claude Code then says so on stderr.
