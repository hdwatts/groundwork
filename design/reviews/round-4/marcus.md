# Marcus, round 4, plan v5

## 1. My day
**8:30, bug: rounding error in Ruby.** From Inbox, Look finds causes, I pick, `⌘⏎`, `⌘⏎`. The new test must fail first (6.1). *Smile.* But no budget covers writing and failing that test (17).

**9:15, feature: export job.** The spread and **Shape** (3.4) beat asking in Slack.

**10:00, wrong value in a service object.** I want a breakpoint. It is R2 (8.4), so I open RubyMine, find the worktree by hand and attach there. No action opens this line in another editor. *Switch.*

**11:00, `⌘J`.** Row, answer, next (3.1). *Delight.*

**11:30, one-word fix.** Your checkout, type, commit. No ceremony (2). Running one test from its line is R2, so I type the command.

**13:00, a fix I'd rather write myself.** I want the sealed test and the gate, without an agent. **Build** always starts one. *Stall.*

**14:00, colleague's pull request.** Inbox lists it (3.3), but reviewing is R2 (9). *Switch to GitHub.*

**15:00, landing two.** Both whole-app proofs queue on one stack. A flaky end-to-end test fails. The plan ignores flakiness. *Stall.*

**16:00, diff by decision, every change counted (7).** **Go to reason** is the first AI feature I'd miss.

Two hours become three? For agent-sized work, no. For small bugs, perhaps; nothing measures it.

## 2. Scores
| Category | Score | Why |
| --- | --- | --- |
| Usability | 7.3 | `⌘J` and the ticketless path (3.1, 2) are right. No build-it-myself path, no handoff to my IDE. |
| Intuitiveness | 7.2 | Decided, Built, Proven explains itself (1). Core textures and three memory stores need learning. |
| Performance | 6.8 | Good budgets (17), but none for go to definition, server warm-up or test-writing. Servers stay alive for two Code faces (15.4), so a third ticket waits. |
| Functionality | 6.6 | Strong around the ticket. First release lacks a debugger, a test list and reviews (20.2). |
| Security | 7.4 | Honest about full access (18.1), tight phone rule (10.2). |
| Fun | 7.2 | Settling five tickets by key. |

## 3. Six features
- **Built-in agents: strong.** Steer, interrupt, rewind, my own permissions (4).
- **Several tickets: strong.** Overlap warnings come before the build (5.3). One stack is the ceiling.
- **Diffs: strong.** By reason, nothing lost, editable (7).
- **Proof upfront: strong.** Fails first, sealed, run by the app (6). Flakiness is the hole.
- **Phone: adequate.** Safe, but steering is off by default.
- **Memory: adequate.** Small and editable. Its benefit is unproven until S10.

## 4. First release
Enough for agent-built tickets, not a hard bug. Too much to build: seven steps for one or two people.
- **Earlier:** plain breakpoints for Ruby and TypeScript, right after step 3, without **Watch**. Run a test from its line, in step 2.
- **Later:** find by meaning; memory's automatic learning (typed rules first).
- **Out of the first release:** the phone's **Start**. Keep see, pick, answer, stop.

## 5. Missing, errors, cuts
**MUST**
- **Open in my IDE**, at this file and line in the ticket's worktree, until the debugger ships.
- **Build it myself:** same ticket, tests and gate, no agent.
- **Navigation measured in the monorepo.** "Exact answers come first" (8.2) is optimistic for Ruby, where language servers guess at metaprogramming. No spike tests it. Label inexact results; set a pass bar and a time.

**SHOULD**
- Flaky proofs: rerun, show 3 of 5, never call it proven.
- Show **Your word** differently from a test run. Both look solid today.
- Token and time cost for ordinary builds, not only **Try both**.
- Does my checkout's running app use the single stack slot?

**NICE:** hunk staging, blame view.

**Errors**
1. 20.2 says you stay for tests in the first release; 20.1 puts the test list and running from a line in the second.
2. Inbox lists pull requests to review (3.3), but review is R2 (9).
3. S1 requires a VoiceOver user who "decides, edits and lands", before anything is built (15.1, 19).
4. 6.1 says every Must hold has a proof, then allows **No proof**.
5. "Build pressed to agent working, 30 s" (17) ignores the test writer and failing run before the builder (6.4).
6. 3.1's drawing shows Retry webhooks **Stuck** in the rack and **Building** in the pane.
7. Six ticket colours (13) cannot identify every line's ticket in the margin (8.1).
8. 8.5's language list is unmarked, so first release by the plan's own rule; 20.1 puts Java in the third.
9. S4, S6, S8 and S10 belong to no step.

**Cut:** **Disprove**, scenarios as rows, and automatic rule promotion.

## 6. Plan or product?
- Usability, Functionality: a better plan raises both. Fix the MUSTs.
- Performance: missing budgets help, then only measurement.
- Security: yes, if **Guarded** is the default for outside text.
- Intuitiveness, Fun: a working product.

## 7. Eight hours of this?
Probably yes. Ruled tables, muted syntax and almost no motion suit me. But texture in a thumbnail core is unreadable past five layers, and salmon and brick rose sit near survey pink.

## Monday
**Only if** it opens my IDE at the right line, lets me build a ticket myself, and navigation holds up in our Ruby. I'd drop RubyMine when breakpoints arrive.
