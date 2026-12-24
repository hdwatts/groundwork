# Elena: round 2

| Category | Last | Now | Reason |
| --- | --- | --- | --- |
| Usability | 7.2 | 7.6 | Always-visible status, one complete Send screen (§3.2, §6.1) |
| Intuitiveness | 7.0 | 7.5 | Marks follow rules (§3.2); trust prompt says where code goes (§12.1) |
| Performance | 7.3 | 7.5 | Budgets cover waiting on Claude (§10); all targets |
| Functionality | 6.2 | 7.1 | Activity, Record, branch Check (§3.2, §3.6, §7); 300-person rollout deferred |
| Security | 5.0 | 7.1 | Reads pass through the app (§9.3), Flip is gone; previews add a new execution path |
| Fun | 6.8 | 7.2 | "Elsewhere: encrypted, 3" beside "stored in plain text" (§7) |

## Two new tasks

**1. A "Reveal API key" dialog, as previews.** I approve the first preview's source. I ask for "2 px more"; the source is rewritten and runs without another look (§3.4). The **failed** state shows behaviour nobody had specified: I smile. My ordinary browser has that Storybook open too: I stall.

**2. Incident: "did it ever see the leaked staging key?"** Activity lists files read and text sent (§3.2, §9.4). I smile. Then §9.4: the log appears to go "once the ticket is checked, or after 30 days". Finishing destroys my evidence.

**Fixed:** built-in tools off, project settings not loaded, sketch HTML never sent.

## New threats

**Previews**

1. **The app's web view is not the only place the code runs.** Storybook serves the same story to any browser tab, where the app's network limits do not apply. Depending on setup, an open tab may load it unasked.
2. **"Can reach only your Storybook" is still a lot.** Storybook can proxy to backends, and recent versions accept requests from the page to save story files. Hostile story code could change an existing file that way, breaking principle 5.
3. **Import rules do not limit code that needs no import:** `fetch`, `WebSocket`, `eval`, dynamic loading.
4. **S7 omits previews** (§13). It runs at step 0; previews arrive at step 5.

**Overlays and other paths**

5. **Laundering.** A prototype reads its own edits through the same `read` (§4.1). Nothing says anchors reject overlay text, so AI-written code could appear as `▌quoted`. Likewise searches reaching `__groundwork__`.
6. **Write paths are unspecified.** §9.3 promises where writes land, but describes path checks only for reads.
7. **`history` and branch reads** need the secret rules too. Old commits hold leaked keys.
8. **`CLAUDE.md` imports.** If the app follows them, they must not leave the repo.
9. **Pictures carry text.** "Nothing hidden in the HTML can reach it" (§6.1) ignores faint text in the picture, which a builder may read and I may miss.
10. **"One-time token" (§12.1) does not fit** a tool added to Claude Code once (§3.1). Say how it authenticates.

## Missing

- **MUST: Contain previews.** App-written wrapper that refuses to load an option outside the app's web view; block Storybook's save channel and proxied routes; rerun checks on every rewrite; pass S7 before step 5. Moment: task 1.
- **MUST: One path and secret policy for every tool,** including writes, history, branches and imports. Overlay and app folders never count as repo evidence. Moment: a poisoned repo.
- **MUST for 300 people: gate three** (§12.3).
- **SHOULD: Keep the activity log** for a set period, independent of Check. Moment: task 2.
- **SHOULD: Add picture text to S7.** Moment: Send.

## Cut

- **The `groundwork` shell command.**
- **Previews, until contained.**

## After reading DECISIONS.md

Scores were written first and are unchanged.

- **Accept:** C1, C9 (HTML), R50, R52, R53.
- **Accept the premise, not the conclusion, on preview approval.** Constant asking trains blind clicking, but the web view is no boundary while other browsers can run the story.
- **Reject "a by-product of C1" as closing R47.** The log exists, but §9.4's wording may delete it at Check.

## What holds each category back

| Category | Limit | Fixed by |
| --- | --- | --- |
| Usability | Unknown friction over a long day | Building |
| Intuitiveness | Whether people read inferred as "not proven" | Building |
| Performance | Speed with only the app's tools (S2, S4) | Spike |
| Functionality | Organization controls | Building; already planned |
| Security | Preview containment and uneven tool policy | Plan, to about 8; then S7 results |
| Fun | Feel | Building |

**Worse than v1:** previews put AI code into a running server unasked after the first approval. Still safer than Flip.

## Monday?

**No** for 300 engineers. **Only if** for a pilot of up to ten: gate two met, S7 passed, previews off.
