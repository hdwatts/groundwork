# Sam, tech lead: round 3

| Category | Last | Now | Why | Held back by |
| --- | --- | --- | --- | --- |
| Usability | 7.7 | 8.0 | Changed since sent and Copy changes (§3.6) close my Wednesday problem. | Real interrupted days: building |
| Intuitiveness | 7.8 | 8.2 | "Claude · no code" needs no legend, and the letter keys are gone (§3, §3.2). | Watching new users: building |
| Performance | 7.5 | 7.5 | Same targets, still unmeasured (§10). | S1, S2, S4: building |
| Functionality | 7.7 | 7.8 | Export serves Dana's agent (§3.6), but Check lost its starting point (§7). | One paragraph of plan, then S2 |
| Security | 8.0 | 8.1 | Nothing of Claude's lands in the repo while exploring (§3.4, §12.1). S7 has a pass bar and a consequence. | S3, S7: building |
| Fun | 7.8 | 7.9 | "Priti · 4 days" and "Claude agreed". | Feeling the wait: building |

## Two tasks

**Priti answers late.** Her reply becomes a row, I pick, and the ticket shows Changed since sent. Copy changes goes to Dana. Smooth.

**Friday: checking a small fix that went straight to main** (new). Check starts "where the branch left main" (§7). This work never left main, so there's nothing to compare. Dana's branch, once merged, has the same problem. v2 recorded a starting commit; v3 dropped it. **Stall.**

## Errors and contradictions

1. **Check has no baseline for work on main or already merged** (§7, §9.4). Store the commit again and use it when there's no branch point.
2. **Settled by the repo now reads "Your choice"** (§6.1, line 5). The repo settles exponential backoff, yet the builder is told to choose. That invites a second convention. It should say "Follow".
3. **The Send screen doesn't tell "I passed" from "I never looked".** Both sit under Your choice; order alone separates them. Mark the open ones.
4. **"Sent" is undefined** (§3.6, §9.4). I hand over with Copy or Export. If only Claude Code counts, To check and Changed since sent miss most of my tickets.

## Made worse

Items 1 and 2. Also, the Waiting group is gone from the ticket list, so I open tickets one by one to see whom to chase. Show the name and age on the list row.

## After DECISIONS.md

No scores changed. Folding five states into three was right on screen, but it leaked into the ticket text.

## Missing

**MUST:** none. **SHOULD:** the four fixes above. **Cut:** nothing more.

## Monday

**Yes.**

## Another revision, or the first spike?

**Build the spike.** The four errors are about ten sentences; correct them in place, without another review round. What I can't judge from paper is whether Claude finds the decisions my team would have argued about. S2 answers that with twenty of our old tickets; no wording will.
