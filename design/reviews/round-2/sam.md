# Sam, tech lead: round 2

| Category | Last | Now | Why |
| --- | --- | --- | --- |
| Usability | 6.6 | 7.7 | Tickets sorted by what needs me (§3.6) fit my day. After Send, a changed answer has nowhere to go. |
| Intuitiveness | 7.7 | 7.8 | Waiting and Left to Claude say what they mean (§2.1). Four marks, five states and a dozen letter keys (§3.2) take most of that back. |
| Performance | 7.3 | 7.5 | Every wait has a target (§10), but none is measured. |
| Functionality | 5.7 | 7.7 | Ask someone, Record, branch Check and Copy (§3.6, §7) let a teammate act on a ticket. A teammate's *agent* is still short-changed. |
| Security | 7.6 | 8.0 | One set of read tools with one set of rules (§9.3). Capped until S7 runs. |
| Fun | 7.7 | 7.8 | Priti's name on her own decision is a small joy. |

## Task 1 (new): Priti answers after I've sent

*"Who sees failures?" belongs to Priti. Dana starts today.*

1. `W`, "Priti", paste into Slack. **Smile.**
2. Send reads "Unanswered. Do not choose." Right for Dana. For an agent, "build so either answer fits" (§6.1) invites an abstraction nobody wanted. I'd default to "do the rest, stop before this".
3. Other decisions depend on Priti's. Those appear only "once they are made" (§2.1), so the ticket never mentions them. **The ticket is silent about exactly the questions it knows are coming.**
4. Copy into Linear, attach the Record. Dana reads why job retries lost and doesn't message me. **This was the point.**
5. Wednesday, Priti replies and I paste it in. Dana has yesterday's text and a "dated snapshot" (§3.6). The app doesn't show that the ticket changed after sending, and I can't copy only the change. **Stall.**
6. Dana uses Claude Code on a UI ticket. My text points to pictures in `.groundwork/` on *my* Mac (§6.2). Her Record is HTML meant for a browser, and the Markdown version has no pictures (§3.6).

## Task 2: Monday triage, then Check on her branch

1. `⌘0`. Nine tickets, grouped.
2. **Recheck** shows none, but anchors are rechecked "when you open a ticket" (§5.4). So the group can't know about tickets I haven't opened. **A zero here is false reassurance**.
3. **Waiting** has a count but no age. I need "Priti, 4 days".
4. `C`, Dana's branch, nothing checked out. But the starting point is *my* commit from Tuesday, and she branched from Thursday's main. The plan doesn't say which wins. If it's mine, two days of other people's merges land in the check.
5. "Payload in plain text. Elsewhere: encrypted, 3." **Best line in the app.** Copy into her PR.

## Cost

"~180k tokens" before `P` is honest, but my first prototype has no history to estimate from. Usage is stored per ticket (§9.4) but shown only in Activity.

## After reading DECISIONS.md

No scores changed.

- **Accept:** Flip gone, no money figure (R10), own MCP servers later (R5), no tracker sync.
- **Not finished:** the shareable file (R21) assumes a human reader, and the ticket list (C16) has a stale group.

## Missing

**MUST:** none. Round 1's three are met.

**SHOULD**
1. **Changed since sent**: a mark in the list, and Copy for only the differences. *Task 1, step 5.*
2. **Recheck in the background for unopened tickets**, or show "last checked". *Task 2, step 2.*
3. **Name hidden dependents** under Unanswered: "Two more decisions follow from this." *Task 1, step 3.*
4. **Compare from where the branch left main**. *Task 2, step 4.*
5. **An agent-readable Record**: Markdown plus a pictures folder. *Task 1, step 6.*

**NICE**
- Age on Waiting. Usage on list rows.

## Cut

- **Skills as text, per repo (§9.3).** Little gain.
- **`U` Matches.** `O` is one key and my editor is better.

## What holds each category back

| Category | The one thing | Fixable by |
| --- | --- | --- |
| Usability | Nothing after Send handles change | Plan |
| Intuitiveness | Number of marks, states and keys | Mostly building |
| Performance | Unmeasured waits on Claude | Building only (S2, S4) |
| Functionality | Post-send changes and the teammate's agent | Plan, then S2 |
| Security | Flags being honoured under attack | Building only (S3, S7) |
| Fun | Whether those 20 seconds feel alive | Building only |

## Monday

**Yes**, for my own tickets and for Check on teammates' branches.

**Worse than v1:** more marks and keys to learn, dependents that vanish behind a waiting question, and a Recheck count that can mislead.
