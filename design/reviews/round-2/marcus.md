# Marcus, round 2

| Category | Last | Now | Reason |
| --- | --- | --- | --- |
| Usability | 7.0 | 7.8 | A Look now visibly ends (§3.2), and I can start from a session or shell (§3.1). |
| Intuitiveness | 7.0 | 7.5 | Four marks assigned by rule (§3.2) read at a glance. Still many keys behind the six. |
| Performance | 6.5 | 7.3 | Waits have budgets, including small bugs (§10). None are measured, and search is now the app's own (§9.3). |
| Functionality | 5.8 | 7.2 | Causes as columns, text matches, IntelliJ by name (§3.2, §8.1). Library behaviour is still a guess (§5.1). |
| Security | 7.9 | 8.3 | Claude's own tools are off, the app does the reading, and S7 attacks it (§9.3, §13). |
| Fun | 6.3 | 7.1 | The pick stays hidden until I've looked, then tells me if Claude agreed (§3.2). |

## Task 1: a bug (new). Totals off by a cent in some currencies

1. `⌃⌘G`, one sentence, `⏎`. "Looking · 23 files". And it stops.
2. "Done · 1 decision: what is the cause?" Rounding per line, rounding after conversion, or a wrong scale in the mapper. None dressed as fact (§5.2). **Smile.**
3. `U` on `setScale`: text matches, labelled as text matches. Honest. `O` puts me in IntelliJ, right project, right line. **Smile.**
4. The mapper's scale comes from a library default. "Not in repo", so a guess. I check it in the debugger and type the answer in with `E`. Acceptable.
5. I fix it myself.

Against IntelliJ alone: roughly even. Median Look 45 s, slow case 90 s. §14 allows small bugs "one extra minute of human time" without saying whether waiting counts. It should.

## Task 2 (new): split a column while old and new versions run together

1. Look. "Old and new running together" and "Rolling back" appear without my asking (§3.5). **Smile.**
2. Spread shows two migration styles, "newest use Nov 2026" on one. We reformatted the repo in November. Git dates show when a line was touched, not when a pattern was chosen. §3.3 calls that where the team is heading. That's an inference shown as fact. **Annoyed.**
3. One decision waits on our DBA. The ticket says "Do not choose. **Build so either answer fits**, or stop and ask." I've spent eighteen years deleting such code. An agent will give me an interface and two implementations. **Stall.**
4. A colleague's branch arrives. `C`, no checkout needed. "Made without you: old column dropped in the same release. Elsewhere: two releases, 3." Still the best thing here.
5. I press `O` on that line. The branch isn't checked out, so IntelliJ opens *my* version, at the wrong line. Not covered.

## New problems

Besides the three above (§6.1, §7, §3.3):

- S2's ten small bugs are timed, not judged (§13). A fast wrong cause passes.
- "Never changes an existing file" (§1.3), yet it edits `.git/info/exclude`. Say so.
- Replacing Claude's own search is a sound safety trade, but S4 allows exploring to be 25% slower.

## Missing

- **MUST:** none. All three were met.
- **SHOULD:** unanswered items say "leave it out, or stop and ask".
- **SHOULD:** S2 records whether the true cause was among the columns.
- **SHOULD:** from Check, `O` opens the branch's version, or says it can't.
- **SHOULD:** newest use counts when a use was added, and ignores bulk commits.

## Cut

- **Preview's file writing**, if S8 is anything but clear. It's the only thing that still touches my checkout.

## After reading DECISIONS.md

Scores unchanged. I accept R42 (library sources belong in my editor), K1, K4 and K5. I don't accept R7's claim that newest use "prevents copying a retired one"; it hints.

## What holds each category back

| Category | The one thing | Fixed by |
| --- | --- | --- |
| Usability | Whether a small bug costs me nothing | Building (trial) |
| Intuitiveness | Whether the marks still get read in week three | Building |
| Performance | Look time with home-made search on a big JVM repo | Building (S2, S4) |
| Functionality | Whether the right cause or decision is found | Building (S2), once the plan measures causes |
| Security | Limits rest on Claude Code obeying its flags | Building (S3, S7) |
| Fun | Being right often enough that I stop checking | Building |

## Monday

**Yes**, for features and bugs with rival causes, plus Check. Known fixes stay in IntelliJ, as §2.2 says. Fix the four SHOULDs, then stop writing and run the spikes.
