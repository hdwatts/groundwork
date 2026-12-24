# Maya, round 3

| Category | Last | New | Why |
| --- | --- | --- | --- |
| Usability | 7.8 | 8.1 | `[` `]` and constraints carried over (3, 3.1). |
| Intuitiveness | 7.7 | 8.1 | "Claude · cites" needs no legend (3.2). |
| Performance | 7.4 | 7.5 | Rechecks run in the background (5.4). Look times are still guesses (10). |
| Functionality | 7.6 | 7.7 | Two clear routes for undecided items (6.1), but repo conventions got weaker. |
| Security | 8.0 | 8.2 | Resume and preview files are gone (12.1); S7 tests the rest. |
| Fun | 7.7 | 7.8 | Being told whether Claude agreed, after I pick (3.2). |

Scored before opening DECISIONS.md; unchanged after.

## Two tasks

**Rate limiting on our public API, from my session.** Options, locations and constraints arrive together. I pick and type my own reason. Smooth.

**A new background job, left mostly to Claude.** Our `CLAUDE.md` settles queue naming and backoff. On Send, those appear under **YOUR CHOICE. Say what you chose.** I stalled there: it isn't the builder's choice.

## Errors and regressions

1. **Settled conventions are now offered as free choices** (2.1, 6.1). v2 had "Settled by the repo". v3 folds that into Left to Claude, so the ticket says "Backoff. Suggested: exponential". That invites the builder to depart from it. Restore one heading: **FOLLOW THE REPO**. This is the only thing I'd insist on.
2. **The same merge skews a metric** (14). "Share you made yourself, under 40%: raise the bar" will count settled items as decisions I skipped. Exclude them.
3. **Check breaks the speaker rule** (7 against 3.2). "Payload is stored in plain text" is Claude's sentence, but it shows a bare file and line, which means "you are looking at the code itself". "Elsewhere: encrypted, 3" has no speaker either.
4. **Possible double load** (9.3). The run loads user settings *and* the app passes my `CLAUDE.md` as text. Check in S3 that it doesn't arrive twice.

## DECISIONS.md

I accept H10: I asked for Resume, and removing it is right. Q15 is a better answer than mine. The record never explains merging "settled" into "left", which is where error 1 came from.

## Missing

**MUST:** none beyond item 1. **NICE:** read-only MCP servers, later. **Cuts:** none.

## What's holding each category back

All six now need building, not writing:

- **Usability:** beating my terminal daily.
- **Intuitiveness:** people reading "cites" as "not proven".
- **Performance:** Look times in a big monorepo.
- **Functionality:** finding decisions I'd miss.
- **Security:** flags holding against hostile input.
- **Fun:** feeling instant.

## Another revision, or the first spike?

**Build the spike.** Items 1 to 3 are a few lines; fix them. Start with S2: if Claude can't find the decisions that matter, none of the rest does either.

## Monday?

**Yes**, for pattern choices, migrations and Check. Bugs stay in my terminal.
