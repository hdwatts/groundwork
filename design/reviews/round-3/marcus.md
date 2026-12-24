# Marcus, round 3

| Category | Last | Now | Reason |
| --- | --- | --- | --- |
| Usability | 7.8 | 8.0 | Undecided items now say stop or choose, never "support both" (§6.1). `O` can't open the wrong version (§7). |
| Intuitiveness | 7.5 | 8.0 | Letter keys gone, and "Claude · no code" needs no legend (§3, §3.2). |
| Performance | 7.3 | 7.4 | Waiting counts as my time (§14). Still only targets. |
| Functionality | 7.2 | 7.2 | S2 now judges causes (§13). Text matches are gone, and a picked cause reads as decided (§6.1). |
| Security | 8.3 | 8.4 | Nothing written outside one folder, and one policy for every tool (§9.3). |
| Fun | 7.1 | 7.2 | "Your reason is yours" (§3.2). |

## Two tasks

**Bug (new): a nightly export sometimes skips a customer.** Causes as columns, I type in what the logs showed, `1`, `⌘O` into IntelliJ. Then I try the handoff. The template has only DECIDED, so my best guess goes out under that heading. v2's walkthrough said "Likely cause"; v3 dropped it. An agent told a cause is *decided* will fix that cause, true or not. **Stall.**

**Feature: the DBA question, again.** "ASK FIRST. Do the rest, and stop before this." **Smile.** Spread says "2 added this year" and skips commits over 100 files. Good.

## Errors and contradictions

1. **A picked cause is sent as DECIDED** (§6.1), against §5.2's "never shown as a finding". Print "LIKELY CAUSE. Confirm it first."
2. **The weakest-step rule drowns its own signal** (§3.5). "Worker dies" never has code, and neither does a **new** step. So nearly every failure scenario ends "no code", for both options. Exempt the event I typed, and mark new steps as new.
3. **S2 has no fallback for bugs** (§13). If the true cause appears in 4 of 10, what happens? Say: drop causes, send bugs to the terminal.
4. **Stop and undo have vanished** (§3). v2 had keys for both. Say where they are.

## Made worse

Text matches are gone. I accept X1: `⌘O` is better. H7 had the right aim and caused item 2. After DECISIONS.md, scores unchanged.

## Missing and cuts

No MUSTs. Items 1 to 4 are SHOULDs, about a line each. No cuts.

## What holds each category back

All six need a build now. Usability: the trial. Intuitiveness: whether people read "cites" as "not proven". Performance: S2 and S4. Functionality: S2, plus item 1, which the plan can fix. Security: S3 and S7. Fun: being right often enough.

## Another revision, or the first spike?

**The spike.** Make the four one-line fixes and close the document. S2 would tell you whether Claude finds the decision that caused the rework, and nothing else here matters if it doesn't. It needs no app, just old tickets. Run it first.

**Monday:** yes, for features and rival-cause bugs, plus Check.
