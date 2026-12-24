# Maya, round 2

| Category | Last | New | Why |
| --- | --- | --- | --- |
| Usability | 7.0 | 7.8 | It starts where I work now (3.1). No key is given for moving between decisions (3.2). |
| Intuitiveness | 7.8 | 7.7 | `E` is fixed and states are clearer (2.1). But "inferred" reads stronger than its rule, and there are more letters to learn (3.2). |
| Performance | 7.0 | 7.4 | Full-table targets and visible work (10, 3.2). Still guesses until S2. |
| Functionality | 6.3 | 7.6 | Activity, history, skills, Check on a pasted plan (3.2, 9.3, 7). My MCP servers are still out. |
| Security | 7.6 | 8.0 | One enforced read path, tested by S7 (9.3, 13). Resume in terminal is an unexamined exit. |
| Fun | 7.6 | 7.7 | "Newest use" is lovely (3.3). |

Scored before opening DECISIONS.md; unchanged after.

## Task 1: payout idempotency, again, from my session

"Open those two in Groundwork", `⏎`, and I'm looking. **Big improvement.** `A` shows searches, files and rejected quotes, so I can stop it when it wanders.

"Newest use 2023" against "Nov 2026" saves me digging through blame. **Smile.**

One loss: the handover carries options and code locations (3.1), not what I told that session. "The provider retries for three days" gets typed again.

Next, the marks. "Inferred" means Claude's conclusion plus *any* confirmed code. A wrong conclusion with an irrelevant line attached outranks an honest guess. 5.1 admits this; the cell doesn't.

## Task 2 (new): splitting a column out of `users`, sent at 6 pm

Look proposes five decisions. **Old and new running together** and **Rolling back** are added without my asking (3.5). Exactly right.

I want to jump from decision 1 to 4. v1 had `J` and `K`. v2 names no key, only that focus advances after a pick.

I settle three and leave two open. `⌘⏎`. The ticket now tells the builder: "Do not choose. Build so either answer fits, or stop and ask" (6.1). **Hard stall.** Right for "waiting for Priti", wrong for "didn't get to it". Overnight, I get either an abstraction supporting two answers or an agent that stopped at 6:04. That's worse than my one-line prompt. `⇧D` avoids it, if I remember.

Next morning, `C` on the branch. "Elsewhere: encrypted, 3" is exactly what I'd have looked up.

## New problems

1. **Open and Waiting share one instruction** (6.1).
2. **Previews aren't invisible to my other sessions** (3.4). `.git/info/exclude` hides files from git. It doesn't hide them from `tsc`, watchers or test globs. A half-written story could fail type checks for the agent working beside it.
3. **Resume in terminal** (3.2) isn't specified. Does it reopen with my normal tools? Then a session that read hostile text gains a shell, and 12.1 never mentions it. Fork it, and say what changes.
4. **Which `CLAUDE.md`?** 9.3 says "the repo's". I have nested ones and a personal one.

## DECISIONS.md

- **Accept:** hooks off (R6), since nothing is left for my guard to intercept. No tmux (R54). Boilerplate kept (K9): folded, marked, and it's in the original ask.
- **Accept, reluctantly:** MCP servers later (R5). The boundary is worth more.
- **Don't accept:** R14 as applied to every open decision. Its reasoning covers *product* questions only.

## Missing

**MUST**
- Next and previous decision keys.

**SHOULD**
- Split Open from Waiting in the ticket. Open: "choose, and say what you chose". On Send, one key flips it.
- Carry my stated constraints over from the source session, as `▪ yours`.
- Keep previews out of type checks and tests, or say plainly that they aren't.
- Define Resume and nested `CLAUDE.md`.

**NICE**
- Read-only MCP servers.

## Cut

- **Save as Markdown** (3.6). One format is enough.
- **Auto-revealing the pick when I open a cell** (3.2). `R` only.

## What's holding each category back

| Category | The one thing | Fixable by |
| --- | --- | --- |
| Usability | Decision navigation and the open-decision instruction | Plan |
| Intuitiveness | What "inferred" promises | Plan |
| Performance | Real Look times in a large monorepo | Building only (S2, S4) |
| Functionality | Whether it finds decisions I'd have missed | Building only (S2) |
| Security | Flags holding against hostile input | Building only (S7); Resume is a plan fix |
| Fun | Whether it feels instant | Building only |

## Monday?

**Yes**, for pattern choices, migrations and Check, once there's a key to move between decisions. Bugs stay in my terminal, and the plan now agrees. After those small fixes, stop revising and run S2.
