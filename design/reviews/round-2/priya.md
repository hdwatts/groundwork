# Priya, principal engineer: round 2

Scored before DECISIONS.md; unchanged after.

| Category | Last | New | Reason |
| --- | --- | --- | --- |
| Usability | 7.2 | 7.9 | Parent changes, Tickets and Resume are defined (§2.1, §3.6). More letter keys. |
| Intuitiveness | 7.6 | 7.9 | Decision states and marks now mean one thing each (§2.1, §3.2). |
| Performance | 7.0 | 7.7 | Scale is budgeted and tested (§10, S2). Every search now depends on our own tools (S4). |
| Functionality | 5.8 | 7.8 | Several repos, rollout rows, Record (§3.1, §3.5, §3.6). Send and Check still think in one repo. |
| Security | 7.4 | 8.1 | One enforced read path (§9.3). Resume in terminal bypasses it. |
| Fun | 7.4 | 7.8 | Picking first, then seeing whether Claude agreed (§3.2). |

## Task 1 (new): review a colleague's RFC

The RFC backfills a two-billion-row table online.

1. I paste it and press `⏎`. The status shows files and searches. **Smile:** Activity lets me see what it did not look at.
2. Decisions the RFC never mentions appear. **Old and new running together** and **Rolling back** are required rows (§3.5). My first two review questions.
3. I pick against Claude, because our replicas cannot take the write load. **Stall: nowhere asks why.** `Decision` stores Claude's `decidingRow`, but no reason of mine (§9.4). Send and Record still print a "Why" (§6.1, §3.6). The plan does not say what appears when I disagree. A committed record could give a reason nobody held.
4. In the scenario, step 3 is a guess, yet the outcome that follows it, "Delivery is lost", is marked inferred (§3.5).
5. I send the Record to the author. Good.

## Task 2: the event contract again

1. `+` adds the consumer repos. "Not found in billing, ledger" names its scope. Round 1 objection answered.
2. **New doubt:** excerpts come from my disk. My copy of a consumer may be three months old, and the app never fetches (§12.2). "Quoted" would be true of my laptop and false of production.
3. **Send:** Claude Code opens in one directory. "Follow: app/models/…" names no repo (§6.1).
4. **Check** takes "a branch" (§7), and the baseline holds one commit (§9.4). My change is four branches in four repos.
5. A month later I reopen. **5 → 6** is the feature I asked for, but the plan contradicts itself. "5 places" counts anchors Claude confirmed (§5.1). Rerunning a search counts matches, 14 in the mock's `retry_on` search. Without a model, the app can report 14 → 15. It cannot know the new match is a sixth *use of the pattern*.

## DECISIONS.md

- **Accept:** C1 to C4, C12, R19, R20, R23, and cutting Flip and drawn flows.
- **Accept, R5:** other MCP servers wait. The boundary matters more.
- **Not yet, R22:** right intent, unsound mechanism.

## New problems

- **Resume in terminal** (§3.2) reopens an exploring session, which may have read hostile text, in normal Claude Code with a shell. §12.1's threat table omits it. Warn there.
- **"Build so either answer fits"** (§6.1) invites an abstraction nobody asked for. For costly decisions, "stop and ask" should be the only instruction.

## Missing

- **MUST: my reason on a pick.** Let me mark the row that decided it, or type one line. Optional. If I give none, Send and Record say "no reason given".
- **SHOULD: honest recounts.** "14 → 15 matches, 1 new, not reviewed."
- **SHOULD: the age of each checkout** beside its repo name: commit date and last fetch.
- **SHOULD: Send and Check across repos.** Repo names in every path, one baseline and branch per repo.
- **SHOULD: weakest-step rule** for scenario outcomes.

## Cut

- **`N`, `W`, `M` as default letters.** Buttons are enough.

## What holds each category back

| Category | The one thing | Who can fix it |
| --- | --- | --- |
| Usability | Multi-repo work ends at Send | Plan |
| Intuitiveness | Whether people read "inferred" as a warning | Only building |
| Performance | Search quality and speed with our tools at scale | Only S2 and S4 |
| Functionality | The reason for a pick is not captured | Plan |
| Security | Flags must hold, and hostile repos must fail | S3 and S7; Resume is a plan fix |
| Fun | Whether the found decisions are good ones | Only S2 |

## Monday?

**Yes, for single-repo designs and RFC review**, once S2 and S4 pass. I would show its tables in a design review now. I would not commit a Record until it states my reasons.
