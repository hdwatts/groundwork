# Maya, round 1

| Category | Score | Why |
| --- | --- | --- |
| Usability | 7.0 | Keys are good (3.2), but work that starts in my terminal has to be retyped (15.2 item 1 is deferred). |
| Intuitiveness | 7.8 | One table, two gestures (1, 1.2). `E` is the exception: 3.2 and 8.2 disagree on what it does. |
| Performance | 7.0 | Real UI budgets with a build gate (10). But 20 s to the *first* decision, and no target for a full table. |
| Functionality | 6.3 | My skills, MCP servers and hooks are all off, with no way to turn them on (9.3). |
| Security | 7.6 | No shell, no write, exact text before send (6.1, 12). But my guard hooks go off (9.3) and no screen says so. |
| Fun | 7.6 | Blink (3.4) and "Made without you" (7) are delightful. Watching cells pulse is not (10). |

## Task 1: a pattern choice that starts in my terminal

I'm mid-session on payout idempotency. Claude offers two approaches: a unique key in Postgres, or a lock in Redis. I want the table now.

I can't have it. "Put those two suggestions in Groundwork" is post-MVP (15.2). So I hit `⌃⌥Space`, retype the problem, and a new session re-reads what my first one already knows. **First stall, and it's at the front door.**

Then I wait, 20 s at the median and 45 s at p90 (10). In my terminal I'd watch it grep and interrupt when it goes wrong. Here I get "a quiet pulse". Claude's text is "kept in a log and not shown" (9.3), and "you never see the failed attempt" (5.1). **That is precisely the kind of hiding I delete tools for.** *Where it looked* is half of whether I trust the answer.

The table is good: real excerpts read from disk, a pick that has to name its deciding row, guesses hatched. `Space` opens the spread: actual uses, side by side. **Smile.**

I ask "why did we stop using the Redis lock?" The answer is in `git log`. The explorer has only Read, Grep and Glob (9.3), so it will guess or miss it.

I correct a cell with `E`. Section 3.2 says I write the cell. In 8.2 step 3, I paste a fact and *Claude* rewrites it. Which? And if that was the deciding row, does the decision go to Recheck? 5.3 only promises that for `X`.

Send is the best screen in the plan: templated, exact, strikeable (6.1).

## Task 2: a bug, then checking a build

Bug: a React filter resets on back-navigation, cause unknown. Per 8.1, I press `⏎`, it finds the code, I send, and a fresh session finds it again. My open terminal would have found it and fixed it in one go. Section 2.2 should admit that.

Check: I press `C` after an agent has built a feature. Decided against Built, anchored in the diff, plus **Made without you**. **Big smile.** I do this by hand today, badly, at 6 pm.

Two snags. I "drag files in or out" of **Not this ticket** (7), and I don't drag. And Check only works on Groundwork tickets, though most of my work starts from a plan-mode plan.

## Why isn't this just a prompt?

The comparison table *is* a prompt; I could write that skill this afternoon. Three things aren't: anchors the app verifies itself (5.1), hunks counted so none go missing (4.2), and Check (7). Lead with those.

## Missing

**MUST**

1. **Show the agent's work.** One key opens a live view of tool calls, files read, searches, rejected anchors and the exact command line, plus a way to resume that session in my terminal. Needed while waiting in task 1.
2. **Start from my session, in the MVP.** Move 15.2 item 1 forward, and add a shell command that opens a ticket from the current directory. Needed at the start of task 1.
3. **My setup, opt-in per repo.** Let me allow named skills, MCP servers and hooks, and show which are off. Our conventions live in skills too, and one of my hooks blocks sensitive reads.

**SHOULD**

- Read-only git history (log, blame) as evidence, for "why did we stop?"
- A key for every mouse gesture: `⌥`-click on a sketch element, dragging files, unfolding a column. Section 12 promises this; 3 and 7 don't show it.
- Check against a pasted plan, without a prior ticket.
- Model choice, and tokens used per ticket.
- A time target for all cells filled, measured in a large real monorepo in S2.

**NICE**

- Send into an existing tmux pane.
- Rebindable keys. `⌃⌥←/→` clashes with common window managers.

## Cut

- **Flip (4.3).** Six rules, a journal and a floating strip, and it refuses the plan's own outbox example.
- **Drawn flows (3.5).** Keep scenarios as text rows with anchors. Lanes dress up what 3.5 calls reasoning, not simulation.
- **The "Boilerplate" row (4.2).** A folded guess I'd open anyway.

## Monday?

**Only if** I can see what the agent is doing and start from the session I'm in. Then: pattern choices and Check here, bugs in my terminal. As written, I'd try it Monday, admire the spread, and be back in the terminal by Wednesday.
