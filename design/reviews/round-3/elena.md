# Elena: round 3

| Category | Last | Now | Reason |
| --- | --- | --- | --- |
| Usability | 7.6 | 7.8 | Five keys and `⌘K` (§3) |
| Intuitiveness | 7.5 | 7.9 | Cells say who is speaking; no symbols (§3.2) |
| Performance | 7.5 | 7.5 | Still targets (§10) |
| Functionality | 7.1 | 7.1 | Repo rules lose force at handoff (§2.1, §6.1) |
| Security | 7.1 | 7.8 | Values, not code, in Storybook; one tool policy (§9.3, §12.1) |
| Fun | 7.2 | 7.3 | Disproving a claim on first run (§3.7) |

## Two new tasks

**1. Store webhook payloads.** `CLAUDE.md` says "encrypt payloads". Settled items now sit under **Left to Claude** (§2.1), and Send prints that group as **YOUR CHOICE** with a suggestion (§6.1). My policy reached the builder as an option.

**2. Red-team a repo.** I commit `.groundwork` as a symlink to a folder outside. Send would write there (§6.2): the path policy names Claude's tools (§9.3), not Send. My other attacks fail: I smile.

## Still wrong

1. **Repo rules downgraded** (task 1). Worse than v2.
2. **App writes unchecked** (task 2). Refuse a `.groundwork` that is a symlink or already tracked.
3. **S7 runs too early to prove the app** (§15.1). At step 0 it tests a harness, and it reruns only on Claude Code versions (§13). Rerun it on every app build. §12.3 requires it before *you* use the app; §13 says before *anyone else*.
4. **"Values, not code" has an edge.** A component that renders a property as HTML or a link turns a value into code. Put it in S7.
5. **"Can only fetch pages from your Storybook"** still includes backends it proxies.
6. **Cleanup.** "Nothing in your repo needs cleaning up" (§11) ignores ticket copies in `.groundwork/`.
7. **Deleting a ticket** deletes its files (§12.2), while the log is kept 90 days (§9.4). Which wins?

## Missing and cuts

- **MUST, pilot:** items 1 to 3; one sentence each.
- **MUST, 300 people:** gate three.
- **SHOULD:** items 4 to 7. **Cut:** nothing.

## After DECISIONS.md

Scores unchanged. Accepted: H10, H11, H13 to H16, X5 and X7. The Storybook reversal removes the risk instead of containing it.

## What holds each back

- **Usability, Intuitiveness, Fun:** real use. Only building.
- **Performance:** speed with only the app's tools. Only S2 and S4.
- **Functionality:** item 1, by plan; organization controls, by building.
- **Security:** unproven flags and blocks. Only S3 and S7.

## Another revision, or the first spike?

**The spike.** Fix items 1 to 3 as line edits, without another round. Prose can't raise my security score further. Run S3 and S7 first; if they fail, most of §12 falls.

**Monday?** No for 300. Only if for a pilot of ten: gate two met, S7 passed on the real app, items 1 to 3 fixed.
