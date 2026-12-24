# Fact check of PLAN.md v5

Checked 2026-12-24: live docs, source, CLI 2.1.336. No prompts run. "Tested" means local git or file copies only.

| # | Claim | § | Verdict | Evidence | Fix |
|---|---|---|---|---|---|
|1| No permission flag, so your defaults apply | 4.3, 15.2 | **False when no mode is set** | [Modes](https://code.claude.com/docs/en/permission-modes.md): `defaultMode` in settings counts. Without one, terminals normally start in `auto`, `-p` in Manual. This user's settings.json has none. | Work out the terminal's mode and pass `--permission-mode`. |
|2| Sessions continue with `--resume` | 15.4 | Partly | [Hooks](https://code.claude.com/docs/en/hooks.md): resuming with `-p` does not restore the mode (except plan). | Pass it every time. |
|3| Rules, hooks, skills, MCP, `CLAUDE.md` unchanged | 4.3 | Partly | [Headless](https://code.claude.com/docs/en/headless.md): loaded as in a terminal. But project allow rules need [trust](https://code.claude.com/docs/en/permissions.md), and `-p` never asks. Trust covers worktrees. `CLAUDE.local.md` is [absent from new worktrees](https://code.claude.com/docs/en/memory.md). | Check for the "not been trusted" warning. Copy `CLAUDE.local.md`. |
|4| App holds the agent while proofs run | 6.3, 15.2 | Partly | Hooks: 600 s default timeout; `onFailure` does nothing on Stop. A queued whole-app proof can outlast it. | Set a long `timeout`, or block at once and send results as a message. |
|5| A prompt waits as long as you do | 4.3 | Partly | Hooks: PermissionRequest fires in `-p`. Same 600 s default. No maximum documented. | Set `timeout`. Later, use `defer`. |
|6| Eight Stop blocks in a row end the turn | 15.2 | True, incomplete | Hooks; [env-vars](https://code.claude.com/docs/en/env-vars.md): any tool call resets the count. | Raise it with `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`. |
|7| `onFailure: "block"`; hooks merge | 15.2 | True | Hooks: on PermissionRequest it denies. [`--settings`](https://code.claude.com/docs/en/cli-reference.md) lists merge. | – |
|8| **Always** goes to your own settings | 4.3 | True | Hooks: `updatedPermissions`, `userSettings`. | – |
|9| Snapshots leave staging untouched | 15.3 | True | Tested: index checksum unchanged; untracked files caught, ignored ones not. | They show in `git log --all`. Say so. |
|10| Snapshot 300 ms, hook 50 ms | 17 | Partly | Tested, 20,000 files: 0.15–0.28 s warm, **1.7–2.0 s first**. A snapshot before each edit breaks the 50 ms budget. | Take the first during set-up. Before an edit, save only that file. |
|11| Trial merges touch no files | 5.3 | True | Tested `merge-tree --write-tree`: 0.05 s; files and index unchanged; exit 1 on conflict; accepts hidden commits. | – |
|12| Clones take almost no time | 5.2 | Partly | Tested, 20,000 files: `cp -cR` 5–6 s, plain copy 13 s, one `clonefile()` on the folder 0.17 s. Apple's man page discourages the last. | Budget seconds. |
|13| Warm Rust build folder is reused | 16.3 | Partly | [Cargo source](https://github.com/rust-lang/cargo/blob/HEAD/src/compiler/fingerprint/mod.rs): paths are hashed relative, but source mtimes are compared. Checkout gives new mtimes (tested), so workspace crates should rebuild; registry crates should not. | Restore mtimes of unchanged files. `-Z checksum-freshness` is nightly only. |
|14| Cloned `node_modules` works | 5.2 | Unclear | [pnpm's shims](https://github.com/pnpm/cmd-shim/blob/main/src/index.ts) find programs by relative path, but can embed a given `NODE_PATH`. | Run an offline install after cloning. |
|15| `.worktreeinclude` | 5.2 | True | [Claude Code's convention](https://code.claude.com/docs/en/worktrees.md), not git's. Copies only ignored files that match. | Match its rules. |
|16| Multiple cursors, folding unconfirmed | 15.1 | Outdated | [Editor docs](https://github.com/longbridge/gpui-kit/blob/main/website/component/editor.md), 1.1.0: both exist. | Update. |
|17| No rename or callers | 15.1 | True | [LSP module](https://github.com/longbridge/gpui-kit/blob/main/crates/base/src/input/editor/lsp/mod.rs): definition, code actions, signature help; no rename or references. | – |
|18| Editor accessibility unverified | 15.1 | Partly | [Source](https://github.com/longbridge/gpui-kit/blob/main/crates/base/src/input/base/a11y_text.rs): text, caret and selection are exposed by line, without character positions. Above 1 MiB, only an excerpt. | Add both limits to S1. |
|19| Tests assert on the tree and "what VoiceOver will say" | 16.4 | Partly | [Testing](https://github.com/longbridge/gpui-kit/blob/main/crates/kit/TESTING.md): role and label queries work headless. [Docs](https://github.com/longbridge/gpui-kit/blob/main/website/docs/accessibility.md): they do not check the macOS adapter or announcements. | Keep a real VoiceOver pass. |
|20| Web view draws over everything | 15.1 | Outdated | [gpui-webview](https://github.com/longbridge/gpui-kit/blob/main/crates/webview/README.md): with `gpui-fast`, overlays can sit above it on macOS. Experimental. | Test in S1. |
|21| Zed is GPL | 15.1 | True | [Zed](https://github.com/zed-industries/zed): editor, text, rope, language, project, terminal are GPL. GPUI and small utilities are Apache. | – |
|22| libghostty-vt's C interface is stable | 15.1 | True | [Header](https://github.com/ghostty-org/ghostty/blob/vt-1.1.0/include/ghostty/vt.h): stable from 1.0. [Rust bindings](https://github.com/Uzaaft/libghostty-rs) are third-party. | Cite the header. |
|23| Tailscale Serve, HTTPS, private | 10.1 | True, incomplete | [Serve](https://tailscale.com/kb/1312/serve); [HTTPS](https://tailscale.com/kb/1153/enabling-https): the Mac's name enters a public ledger. | Warn before enabling. |
|24| Passkeys on that name | 10.4 | True by spec | [`ts.net` is a public suffix](https://publicsuffix.org/list/public_suffix_list.dat), so the full host name is a valid ID. [WebAuthn](https://www.w3.org/TR/webauthn-3/) ignores ports, so profiles on one Mac share it. | Check origin and port. Renaming the Mac breaks pairing. |
|25| Signature covers one action, once | 10.4 | Feasible | WebAuthn signs a challenge the Mac chooses. The Mac must tie a random one to action and version, and expire it. | Say the system sheet will not show the action. |
|26| "Face ID or a fingerprint"; key per phone | 10.4 | Partly | WebAuthn reports user verification, which may be a PIN. [Apple syncs passkeys](https://support.apple.com/en-us/102195) across devices. | Say "Face ID or passcode". A passkey is not one device. |
|27| Push through Apple | 10.4 | True | [WebKit](https://webkit.org/blog/13878/web-push-for-web-apps-on-ios-and-ipados/): Home Screen web apps only, after a tap. | Add that step to pairing. |

## Could not verify

- Cargo and `node_modules` reuse in practice: the build test was denied, and a package install failed.
- Real hook waits beyond 600 s, and `-p` behaviour at run time (S3).
- VoiceOver and IME in the kit's editor. IME code exists.
- Passkeys and push on a real iPhone from a `ts.net` page.
- Zed's editor accessibility.
