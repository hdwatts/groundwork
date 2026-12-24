# Marcus, round 1

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 7.0 | §2.2 tells me to skip the app for known fixes, and Send is never blocked. But a Look with no decisions has no defined end (§3.2, §8.1). |
| Intuitiveness | 7.0 | One table for four jobs (§1.2) is easy to learn. The single-letter keys (§3.2) and three ask modes are less so. |
| Performance | 6.5 | The UI budgets are serious and fail the build (§10). The wait I'd actually feel, Look to finished, has no budget, nor does Check. |
| Functionality | 5.8 | Navigation is text search, then asking Claude (§3.3). No callers, no library code. Bugs get one walkthrough, and an easy one (§8.1). |
| Security | 7.9 | No shell, no writes, no network for exploring (§12). Tool enforcement rests on Claude Code, which the plan admits. |
| Fun | 6.3 | Checked anchors (§5.1) and "Same in both, checked" (§4.2) please me. Waiting 20 seconds to hear "0 decisions" doesn't. |

## Task 1: a two-hour bug

Kotlin service. Invoices occasionally get a duplicate line after a retry. I have a stack trace and a suspicion.

1. `⌃⌥Space`, paste the trace, `⏎`. Fine. §2.2 already told me not to bother if I knew the fix. Credit.
2. I wait. §10 targets 20 s at the median and 45 s at the 90th percentile for the *first decision*. My bug probably has none. "0 open" looks the same whether it has finished or not found one yet. **Stall.**
3. An excerpt appears with a solid bar. The bar means "this code exists", not "this is the cause". §5.1 says so honestly, but the screen in §8.1 doesn't. For a bug, the cause *is* the claim, and I see no guess mark on it.
4. The example bug is `slice(0, count - 1)`. Thirty seconds' work. Mine has three plausible causes: a missing idempotency key, transaction scope, or a listener registered twice. The table suits that well, with causes as columns and "what would we see in the logs?" as a row. The plan never offers it. **Annoyed.**
5. I want the callers of `appendLine()`. Not there. `⌘`-click finds definitions by Tree-sitter and text, and asks Claude when there are several. In Kotlin, with interfaces, overloads and extension functions, there are nearly always several. IntelliJ answers exactly and instantly. Here a model picks.
6. `O` opens my editor at the line. **Smile**, if that editor is IntelliJ. The plan never says which editors work or how one is chosen.
7. I fix it myself. Nothing obliges me to hand off. Good.

Time: perhaps two minutes added, possibly five saved. Two hours don't become three. They don't clearly get shorter either.

## Task 2: replace a synchronous tax call with an event

1. Look. Four decisions, two of them real. S2 (§13) passes with up to 25% trivial. Tolerable.
2. Spread shows our two existing event publishers side by side, read from disk. **Smile.** Beats Find Usages for "how do we usually do this".
3. I add "the consumer is down for an hour" as a row and mark it Must hold. A design review in one line. Not waterfall, and I came prepared to say it was.
4. The options touch types from a library jar. Paths outside the repo are refused (§12), so nothing can be anchored there. The plan doesn't say what I'd see. In JVM work that's daily.
5. `P`. Two prototypes, "Not run". Grouping by job is good. I'd trust the shape, nothing else.
6. `F`. My service has no hot reload worth the name, and one option has a migration, so it's refused (§4.3). Useless to me.
7. Send: one screen, built from a template (§6.1). Deterministic. Good.
8. Check: "2 made without you". **Best idea in the plan.** It works on any branch, so presumably on code I wrote too.

## Missing

- **MUST: a clear finish and a time budget for a no-decision Look.** "Done, 0 decisions" distinct from "still looking", with a target and a spike on real small bugs.
- **MUST: exact handoff to IntelliJ.** Named support for `O`, right project window, right line.
- **MUST: mark a bug's cause as a claim.** Several causes become columns; a single cause gets the guess mark unless the code settles it.
- **SHOULD: "Used by"**, labelled as text matches, never as complete.
- **SHOULD: say when code lives in a dependency.**
- **SHOULD: report the trial by ticket size** (§14). "Without losing badly" is not a number. Small bugs should lose zero minutes.
- **SHOULD: define S2 between 40% and 60%.** The middle is where you'll land.
- **NICE: "reproduce with a failing test first"** as a one-key line on bug tickets.

## Cut

- **Flip.** Riskiest feature, fewest tickets, by your own account (§15.1).
- **Asking Claude to choose a definition.** List the matches and let me choose.
- **Flows as drawn lanes.** The scenario row in words does the work.

## Monday

**Only if** the three MUSTs are met. Then I'd use it for the one ticket in five with a real choice in it, plus Check on most branches. For small bugs I'd stay in IntelliJ, and §2.2 agrees with me.
