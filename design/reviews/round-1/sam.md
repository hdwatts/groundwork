# Sam, tech lead: round 1

| Category | Score | Why |
| --- | --- | --- |
| Usability | 6.6 | One ticket is fast (§3.2). Several at once has no screen: §3 names a window, a panel and a strip, and no ticket list. |
| Intuitiveness | 7.7 | "Ask gets a row, pick a column" (§1) sticks after one use. What Copy leaves behind (§6.2) does not. |
| Performance | 7.3 | Real budgets with a build gate (§10) and saved state (§11). The 20 s first decision is unproven until S2, and work queues behind three processes (§9.2). |
| Functionality | 5.7 | Decisions and Check (§7) are excellent for one person. Sharing is "Next" (§15.2), and cost appears nowhere. |
| Security | 7.6 | Read-only sessions, no app network, exact text shown before sending (§12). Tool enforcement rests on an **[A]**. |
| Fun | 7.7 | Blink (§3.4) and "Made without you" (§7) made me grin. Pasting a dead file path into Linear did not. |

## Task 1: product ask to a Linear ticket for Dana

*"Let people archive several invoices at once." Dana builds it. I have 25 minutes, with two interruptions.*

1. Hotkey, paste the Linear issue, `⏎`. Good.
2. Three sketches in four states. The 500 row kills the per-row menu. **Smile.**
3. "Can archived invoices be restored?" is a decision for Priti in product, not me or Claude. My choices are pick, leave open, or `D`. If I leave it open, Send makes it assumed with Claude's pick (§6.1). **Stall.** An unanswered product question now reads like a default.
4. A second ask arrives, so I start another ticket. **How do I get back to the first?** §9.4 mentions "list loading", but no screen or key shows a list.
5. `⌘⏎`, **Copy**, paste into Linear. Short and clear, until `Design: sketch-2.html`. That file is on my Mac, or in `.git/groundwork/`, which "can never be committed" (§6.2). **Dana can't open the design we chose.** She also gets rejected options "by name" only, with no reason, so she'll reopen the argument.
6. I screenshot the table into Linear. The app failed at my job.

Can my team act on this without me? For backend text, nearly. For anything visual, no.

## Task 2: Thursday, picking up and checking Dana's PR

1. Six tickets in flight. I want "which are waiting on me?" There's no such view. **Annoyed.**
2. I open Tuesday's ticket. **Recheck** has a count, my pick stands, and nothing ran without asking (§5.4). Exactly how resuming should work.
3. `C`, and choose Dana's branch. Anchors are checked by reading the file from disk (§5.1), and Dana's branch isn't checked out. The plan doesn't say Check reads from the branch instead. I won't switch branches mid-task for it.
4. The plan notes the commit "when you send" (§7). I used Copy. Did that count? It doesn't say.
5. "Made without you: rows deleted after 7 days." **Big smile.** But **Send back** opens *my* Claude Code, and Dana owns the branch. I need that text for the PR.

## Cost

Each ticket can mean exploring, two prototypes, challenges, refreshes and a fresh checking session. The plan shows none of that spend. My first signal is **Limit reached** (§11), and my build sessions share it. `P` gives no hint that it's the expensive key. The trial (§14) measures minutes and never usage.

## Missing

**MUST**
1. **Share a ticket as one self-contained, read-only file**: tables, picked and rejected options with reasons, code excerpts, sketches in every state. It opens in any browser without the app. Move it from §15.2 to step 2. *Task 1, step 5.*
2. **A ticket list** with open, Recheck, waiting and sent-but-unchecked counts, reachable by one key. *Task 1, step 4; Task 2, step 1.*
3. **Usage per ticket**, and a rough cost beside Prototype before I press it. *Before `P`.*

**SHOULD**
- **Waiting on a person**: a name on a decision, copyable as a question with its options. In the ticket it reads "Unanswered, Priti", not "assumed". *Task 1, step 3.*
- **Check a branch without checking it out**, with **Copy** beside Send back, and Copy recording the baseline. *Task 2, steps 3 to 5.*
- **Paste a teammate's objection** onto a decision as a challenge, with their name kept.
- **Start a new ticket from a decision.** One product ask is often three tickets. The "Not in this ticket" line also needs a way to be filled; §6.1 shows it, but no key or data field (§9.4) creates it.

**NICE**
- Keep the pasted issue link and print it in the copied text.
- One quiet notification when a prototype or check finishes.

## Cut

- **Flip (§4.3).** I get pulled away mid-flip, and now AI code sits in my checkout while another session works there. You'd drop it first anyway (§15.1). Spend the time on sharing.
- **Drag files in or out of Check (§7).** Let me strike a row.
- **`⌘`-click definitions in Spread (§3.3).** `O` opens my editor.

## Monday

**Only if** the shareable file and the ticket list exist. Without them it's a very good private thinking tool, and my decisions still live in my head and in screenshots. I'd use Check alone on Monday if it read a teammate's branch in place.
