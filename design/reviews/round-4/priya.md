# Priya, principal engineer: round 4, plan v5

## 1. My day, four tickets

- **8:30.** Ticket A splits a column that Ruby writes and TypeScript reads. The spread (3.4) beats grep and three tabs, and I'd quote its 12-month count in a review. **Shape**, **Old and new together** and **Rolling back** are the right rows. Delight.
- **9:00. Stall.** Those rows fill with "Claude · proposed", and nothing turns them into a proof. The change is also really four deploys: add, dual-write, backfill, drop. A ticket has one branch and one place (15.5). I plan it in a document.
- **9:30.** B and C build while A waits on a colleague. `⌘J` works. B and C overlap, and I'm warned before the build (5.3). Delight.
- **10:30. Leave.** Three pull requests to review. Inbox lists them (3.3), but reviewing is R2, so GitHub.
- **11:30.** Callers of a Ruby method. Section 8.2 promises "exact answers". With metaprogramming and a GraphQL boundary they aren't. Back to grep.
- **13:00. Leave.** An RFC across three services. `+` only adds repos to read. Google Docs.
- **15:00.** A's sealed test failed first, then passed (6.4). I believe it. The diff by decision reads quickly.
- **16:00.** "Why does settlement wait three seconds?" A colleague decided it. Their ticket is on their Mac (18.3), so I get a commit message, without the rejected options or evidence.

## 2. Scores

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 7.4 | `⌘J`, four faces, one next step (3.1, 3.2). Review and design still leave the app (20.2). |
| Intuitiveness | 7.2 | Decided, Built, Proven teaches itself (1). Textures, cell labels and Recheck take longer. |
| Performance | 7.2 | Real budgets and a regression gate (17). No budget for language-server start, and only two run (15.4) while I hold four tickets. |
| Functionality | 7.0 | Strong within one ticket and one repo. Weak on staged migrations, several repos, lasting decisions. |
| Security | 7.6 | Honest about full access (18.1). "Outside 2" is after the fact. |
| Fun | 7.7 | Spread, sealed tests, Go to reason. |

## 3. Required features

- **Built-in agents: strong.** My own set-up, structured events, steering and rewind (4, 15.2).
- **Several tickets: strong.** Overlaps, turns on one stack, Catch up (5).
- **Diffs: strong.** Every change is placed once and counted (7).
- **Proof upfront: strong.** Fails first, sealed, run by the app (6). The plan's best part.
- **Phone: adequate.** Safe and narrow (10).
- **Memory: adequate.** Small and visible (11). It holds preferences, not architectural reasons.

## 4. First release

Enough for a feature ticket, not for a principal's day of review and design. Too much for one or two people: an editor, three languages, four proof places and a phone service.

- **Earlier:** a thin pull request review, meaning the branch in a worktree, the diff by file and comments through `gh`. Run S6 before step 2 ships and S8 before step 4.
- **Later:** find by meaning, IntelliJ and VS Code key sets, starting builds from the phone, automatic memory rules (suggestions only at first).
- **Out:** following a change into production.

## 5. Missing, wrong, cut

**MUST**
1. **A decision record the team can read.** On landing, write the question, options, pick, reason, anchors and proof to a file in the repo, by choice, as with memory. **Go to reason** reads it on any Mac.
2. **Recheck after landing.** Section 12 rechecks only when a ticket is opened or built. A landed decision whose anchor or assumption has changed must say so.

**SHOULD**
3. **Staged changes:** one ticket, ordered landings, each with its own proof and rollback.
4. **A proof for Old and new together:** run main's existing tests against the new schema.
5. **Mark incomplete navigation:** "12 callers, dynamic calls not covered".
6. **Several repos built as one ticket.**
7. **Stacked branches after a squash merge.** "On top of it" (5.3) doesn't say what happens to the child.

**Contradictions and errors**
- 6.1 says "Every Must hold has a proof", then "A line without one reads **No proof**". 4.4 doesn't say whether such a ticket can read **Ready**.
- 3.1: the rack says Retry webhooks is **Stuck**; its header says **Building** and a row says **Now**.
- "Everything unmarked is in the first", yet 8.5 lists Java unmarked and 20.1 puts it third.
- 3.3 puts reviews in the first-release Inbox; 20.2 sends me to GitHub.
- 10.2 says everything but **Tell** is "a choice from a list", but the phone can also **Ask**.
- S1 needs a VoiceOver user who "decides, edits and lands" before anything is built.

**Cut:** Watch's recorded table until S11 passes, the **What differs** measurements, per-ticket Dock icons.

## 6. Plan or product?

- **A better plan would raise:** Functionality (items 1 to 3) and Intuitiveness (fewer labels).
- **Mostly the product:** the rest. Security waits on S6 and S7.

## 7. Visual identity

Yes, I'd enjoy it. Colour for which, texture for how solid, and one loud colour is a system, not decoration. Test hatching at rack size on a non-Retina monitor, and nine tickets with six tints.

## Monday verdict

**Only if** landed decisions are written to the repo and rechecked. Then yes, for feature tickets.
