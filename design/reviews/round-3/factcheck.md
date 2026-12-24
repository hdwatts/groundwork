# Fact check of PLAN.md v3

Checked 2026-12-23 against live docs, CLI 2.1.336 (`--help` and strings in the binary) and main-branch source. No prompts run.

| # | Claim | § | Verdict | Evidence | Fix |
| --- | --- | --- | --- | --- | --- |
| 1 | `--tools ""` disables built-ins, MCP tools stay | 9.3 | Partly | [cli-reference](https://code.claude.com/docs/en/cli-reference.md): MCP unaffected, but `EndConversation` stays while any other tool remains. | Say "all but `EndConversation`". |
| 2 | App stops if a run reports an extra tool | 12.1 | False as written | Same source: if `EndConversation` is listed, every run stops. `--strict-mcp-config` can still load `claude-artifacts`. | Expect `EndConversation`. Set `CLAUDE_CODE_DISABLE_ARTIFACT=1`. |
| 3 | `dontAsk` with `mcp__groundwork__*` | 9.3 | True | [permissions](https://code.claude.com/docs/en/permissions.md): allow globs work after a literal `mcp__<server>__`. | Name the server `groundwork`. |
| 4 | `--setting-sources user` excludes project settings | 9.3 | True | permissions; also skips `.mcp.json`. | – |
| 5 | App passes "yours and the repo's" `CLAUDE.md` as text | 9.3 | Partly | [Source table](https://code.claude.com/docs/en/agent-sdk/claude-code-features.md): `user` still loads `~/.claude/CLAUDE.md` and rules; project files do not load. **Yours arrives twice**, and its imports bypass the secret policy. Auto memory loads whatever the sources. | Set `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` ([env-vars](https://code.claude.com/docs/en/env-vars.md)), which stops both. Then also pass rules, `AGENTS.md` and any managed file. |
| 6 | Launch line passes that text | 9.3 | Missing | No flag does so. A resumed or forked session reuses its recorded system prompt until compaction (cli-reference). | Add `--append-system-prompt-file`. Send prototype instructions as a message. |
| 7 | `disableAllHooks`; managed hooks still run | 9.3 | True | [hooks](https://code.claude.com/docs/en/hooks.md): this exact `--settings` form beats project settings. | – |
| 8 | `--session-id` and `--fork-session` | 9.3 | Partly | Binary: "--session-id with --continue or --resume also needs --fork-session." The line shown only starts sessions. | Resume: `--resume <id>`. Fork: `--resume <old> --fork-session --session-id <new>`. |
| 9 | Usage limit recognised from error text [A] | 11 | Outdated | `rate_limit_event`, with `status` and `resetsAt`, is [documented](https://code.claude.com/docs/en/agent-sdk/typescript.md) and present in 2.1.336. | Use the event, with text as fallback. |
| 10 | `claude-cli://` link: 5,000 characters, not submitted | 6.2 | True | [deep-links](https://code.claude.com/docs/en/deep-links.md): `claude-cli://open?cwd=<absolute>&q=<encoded>`. | – |
| 11 | It opens "your terminal" | 6.2 | Partly | Last used of iTerm2, Ghostty, kitty, Alacritty, WezTerm, Terminal.app. Nothing opens until a message has been sent in an interactive session. | List them. Check the handler exists; otherwise Copy. |
| 12 | One story by URL | 3.4 | True | [Embed docs](https://storybook.js.org/docs/sharing/embed): `iframe.html?id=…&viewMode=story`. | – |
| 13 | Properties set by address | 17 | Partly | [Args docs](https://storybook.js.org/docs/writing-stories/args) and [parser](https://github.com/storybookjs/storybook/blob/next/code/core/src/preview-api/modules/preview-web/parseArgsParam.ts): strings allow only letters, digits, spaces, `_`, `-`, plus numbers, colours, dates. "Payment failed." is dropped. | Send values from the app's script as an `updateStoryArgs` event on the preview's channel. |
| 14 | "Values, not code" is workable | 3.4 | Partly | JSON values work. Callbacks and JSX cannot be sent unless the story defines a `mapping`. | Say so. |
| 15 | Blocking save and live channels is harmless | 12.1 | Partly | Saving goes over the [websocket](https://github.com/storybookjs/storybook/blob/next/code/core/src/channels/index.ts), and current source accepts it only from the manager page. By source, a [Vite](https://github.com/vitejs/vite/blob/main/packages/vite/src/client/client.ts) socket that never opens only logs an error. But blocking other addresses breaks stories using web fonts, a CDN or an API. | List blocked addresses; allow by choice. |
| 16 | `.groundwork/` ignores itself | 1.3, 6.2 | True | Tested: `git status` empty, even after `git add -A`. | – |
| 17 | WKWebView can block all network | 12.1 | Partly | [WebKit source](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/loader/ResourceLoadInfo.cpp) has a `websocket` rule type. Found nothing showing rules cover WebRTC. | Turn page JavaScript off for sketches if possible ([app scripts still run](https://developer.apple.com/videos/play/wwdc2020/10188/)). Test WebRTC in S7. |
| 18 | `WKWebView` "is an ordinary view that clips and scrolls" | 9.1 | Partly | An `NSView`, but developers [report](https://developer.apple.com/forums/thread/120384) having to forward wheel events. | Forward them unless the design has focus. Add to S1. |
| 19 | `⌃⌘G` is free | 3.1 | Partly | Not in [Apple's list](https://support.apple.com/en-us/102650), but it is IntelliJ's [Select All Occurrences](https://www.jetbrains.com/help/idea/reference-keymap-mac-default.html). A global hotkey takes it. | Different default, or ask at first run. |
| 20 | `⌥⌘` arrows, `⌘L`, `⌘0` | 3, 12.4 | True | No clash in Apple's list or the VoiceOver pages read. | – |
| 21 | `⌃⌥` belongs to VoiceOver | 12.4 | True | [Default modifier](https://support.apple.com/guide/voiceover/general-commands-cpvokys01/mac). | – |
| 22 | GPUI platforms: macOS, Windows, Linux | 9.1 | Partly | [Source 5](https://zed.dev/blog/gpui-own-repository): also the web. | Add Web. |
| 23 | Sources 1, 3, 5, 6; `--bare`; `-p` skips trust; `sandbox-exec` | 9–17 | True | Pages read; `--help`; [headless](https://code.claude.com/docs/en/headless.md); man page says deprecated. | – |

## Could not verify

- Flags running together, and what `system/init` lists (S3).
- WKWebView at run time: my local test failed at rule compilation, probably because of this session's sandbox. Isolated worlds and the non-persistent store were not exercised.
- Whether service workers run in WKWebView on macOS. Stories mocked with MSW depend on them.
- Whether style injection survives every Storybook setup, such as shadow DOM.
- Upstream GPUI accessibility.
