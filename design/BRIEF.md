# Brief

## What the user asked for
A plan and feature set for a modern, next-level "IDE" whose job is **everything around the ticket that isn't code**: prototyping, UI/UX decisions, system design, architecture. It gathers and defines the context for the original prompt or ticket so that agents can then build from a fully fleshed-out ticket.

Hard constraints, from the user:
- MVP supports Claude Code only.
- Opt for speed and ease of use. Native software and GPU rendering where appropriate.
- Do not overengineer unnecessarily.
- Engineers of all levels should love to use it.
- UI copy: avoid extra copy. A label, a count and an action are usually enough. No sentences explaining what the UI already shows.
- The user's machine: Apple M5, 32 GB, macOS 26.
- **Git worktrees are allowed** (user, 2026-12-24: "That restriction is relevant only to a different claude project. For this app, worktrees are allowed"). Earlier versions of this brief wrongly listed them as forbidden, along with a limit of one app stack. How many stacks can run is a per-repo setting.

## The comment that inspired it
> It would be nice if Claude Code could give me all the GUI goodness, debugger integration, etc of IntelliJ PLUS magical AI-driven improvements to "jump to definition" and the like.
> If I say "what are the pros and cons of this pattern vs that one" regarding a new feature, it could show me "here are a few examples of this pattern in this codebase already" with the relevant sections of five files neatly arranged in the interface.
> When I say "your two suggestions both seem reasonable, send one background agent to prototype Idea A, and another to prototype Idea B" give me a visual diff with AI explanations of "this is mainly just boilerplate differences, you can ignore this file" or "here's where the core difference lies, this approach has the core of it in this file while the other approach splits the business logic between these three other ones" instead of just pure "file name + line number" diffing.
> There's probably no shortage of other good ideas around how AI tools can make it easier to absorb a codebase instead of harder.
> If simple code is a solved problem then we're gonna spend more time working on hard code so give me the new wave of tools to work with hard things more easily. Ascii text in a terminal window, or markdown files to review out of band, is not the best we can do.
> Sometimes the art of software is just even thinking of new ways to do things.

## The second quote
> Most of the work it takes to build software is no longer the coding; rather, it is articulating what should be built: the product problem, the high level system design, the process for verifying assumptions. Once we can clearly state these, we hand off execution to Claude to build while we dream up the next big idea.

## Landscape, researched 2026-12-23
- **Claude Code desktop** already has Plan mode, parallel sessions, an app preview pane, diff review with inline comments, arrangeable panes, and PR monitoring. The part of its docs we read describes no pre-coding workspace. Do not rebuild what it does. https://code.claude.com/docs/en/desktop.md
- **Intent (Augment)** is the nearest competitor: a coordinator drafts a "living spec", splits it into tasks and delegates to specialist agents. By its vendor's own account, the spec can update itself to match a wrong implementation. https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators
- **Conductor and similar** orchestrate parallel coding agents. That is execution, not definition.
- **Spec-driven tools (Kiro, spec-kit)** are criticised for one heavy workflow at every problem size (a small bug became 4 user stories and 16 acceptance criteria) and for verbose, repetitive markdown that is tedious to review. The reviewer said a good tool needs "a very good spec review experience". https://www.martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html
- **GPUI** (Zed's Rust GPU UI framework) moved to its own repo on 2026-12-09, Apache 2.0, on crates.io. The announcement makes no API-stability promise. https://zed.dev/blog/gpui-own-repository
- **gpui-kit** (Longbridge, Apache 2.0, "1") offers 75+ components: virtual lists, a code editor with Tree-sitter, dock layout, native Markdown, charts; macOS, Windows, Linux. Its README does not mention an embedded webview, so treat that as an open risk. https://raw.githubusercontent.com/longbridge/gpui-kit/main/README.md
- Verified Claude Code integration facts are in `CLAUDE-CODE-FACTS.md`.

### Reference apps the user pointed to
All three work during or after coding. None has the ticket as its primary surface. Learn from them; do not rebuild them.
- **Bento** (https://bento.threedots.tech/, https://github.com/ThreeDotsLabs/bento). Free, GPL-3.0-only beta. Native Go app using Gio on Metal/Vulkan, terminals on libghostty, language-server editor, diff review. Runs Claude Code, Codex and OpenCode through their official CLIs and logins. README states a window ready in 0.39 s on an M5 Max. Diffs are sorted by importance, with generated and repeated edits folded; a line comment goes straight to the agent. Seatbelt sandbox limits writes to the worktree and blocks reads of ~/.ssh, cloud credentials and Keychain. Its Concierge proposes agents and nothing starts until approved. One worktree per task. Lesson: importance-sorted diffs already exist, so that alone is not a differentiator.
- **Rex** (https://www.superlogical.com/rex, docs at /rex/docs/). Native terminal and multiplexer on libghostty; sessions survive client restarts. Sidebar sorts sessions into working, waiting and done, using a status protocol programs report through rather than screen scraping, plus a resume command. States it collects no telemetry and has no account.
- **T3 Code** (https://t3.codes/, https://t3.codes/docs). MIT control plane for many agents, with desktop, web and mobile clients. Drives the provider CLIs already logged in on the host. Permission-mode ladder, guest links to a live thread, browser preview with element picker and annotations, HTML charts and diagrams rendered inline in replies.
- Gap (our inference): none has codebase answers that feed a ticket, throwaway prototypes compared before a decision, a decision record, or a structured handoff.

## The user's feedback on plan v4 (2026-12-24). This outranks everything above where they conflict.
The user said v4 "is lacking some key features I'd like to have on here":
1. **Multiplexing**: "being able to control multiple tickets/tabs etc at the same time".
2. **Diff viewing.**
3. **Remote control**: "control from phone in a safe and secure way".
4. **Verification checks**: "upfront, how can we tell that the work is done and working properly".
5. **Built-in agents**: "Send sounds like just a copy/paste prompt into claude code. I want the agents BUILT IN to the app."
6. **Persistent memory**: "ways for the app to self improve based on learned behavior from the user. It should refine and clean itself up and be editable by the user."

They also said the "designs" screen of the mockup "looks so barebones and terrible" and "this whole app looks boring from a design perspective".

All six are required, not optional. Decide how each works, and which come first.
Still in force: speed and ease of use, native, no overengineering, minimal interface copy. Worktrees are allowed (see the constraints above).

**The end goal (user, 2026-12-24, outranks everything above):** "Remember, the end goal of this is a modern IDE. A place where engineers can get ALL of their work done." Needing another app for an ordinary part of the job is a gap to close or schedule, not a principle. The earlier framing, "everything around the ticket that isn't code", describes where the product is distinctive, not where it stops.

## The user's answers (2026-12-24)
1. **Audience:** the user and their team.
2. **Platform:** Mac only, "with option to expand".
3. **Permissions:** "Default claude permissions based on what they have set up. Assume full access but be ready to handle permission checks if needed."
4. **Languages:** most modern ones (Ruby, TypeScript, Rust, Go, Java, HTML, CSS, JavaScript and so on). Priority: those in the team's repo.
5. **Phone:** private network.
6. **Memory:** private by default, with single items promoted to the shared repo by choice.
7. **Trackers and hosts:** Linear and GitHub.
8. **Copies of the app under development that can run at once:** the user is unsure. See below.

### The team's repo, measured 2026-12-24 (file names and service names only)
Do not name this repo or its internals in PLAN.md; describe it as "a large TypeScript and Ruby monorepo".
- 19,602 tracked files, 24 worktrees registered. TypeScript 6,797 + TSX 4,815, Ruby 2,902, SCSS 1,458, JSON, Terraform 291, YAML 350, JS/MJS/CJS/JSX 324, Markdown and MDX, shell 125, CSS 127, SQL 96, Python 21, HTML and GraphQL 17 each. No Go, Rust or Java in it.
- So the order is TypeScript/TSX, Ruby, CSS/SCSS, then Terraform, YAML, SQL, shell, Python. Go, Rust and Java come through the same language-server and debug-adapter mechanism.
- Tests: Vitest, RSpec-style Ruby in containers, Playwright end to end. Storybook in two packages, about 170 story files.
- The local stack is a Docker Compose file of about 18 services. Going by the user's own notes for that repo, this 32 GB Mac cannot hold two full copies. Not measured: container memory was not readable from here.
- The repo already deploys an environment per pull request when a label is added, and hibernates it. A ticket's checks could run there when a second local copy won't fit.

**On copies running at once (user, 2026-12-24):** for the team's repo "the answer is 1 worktree. That's where the worktree restriction came from. However, we can maybe start by using the app to improve the app. In which case we should be able to hopefully have many instances up at once."
- So: the number of running copies is a per-repo setting, 1 for the team's repo.
- The first real project built in the app is the app itself.
