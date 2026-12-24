# Priya, principal engineer: round 1

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 7.2 | One table and few keys (§3.2), but changing a parent decision after its children are picked is undefined (§2.1, §9.4). |
| Intuitiveness | 7.6 | Rows and columns need no teaching. "Assumed" means three different things (§2.1, §3.2). |
| Performance | 7.0 | Budgets are measured and gate the build (§10). The slow part, Claude searching a large codebase, has no scale test (S2). |
| Functionality | 5.8 | One repo per ticket (§9.4, §12), and no durable decision record (§15.2). |
| Security | 7.4 | Good read-only design (§9.3, §12), with gaps around our own `read_file` and stored file copies. |
| Fun | 7.4 | Typing a failure and watching both designs replay it (§3.5) is the best idea here. |

## Task 1: change an event contract

`invoice.settled` moves from integer cents to an amount plus currency. The producer is Java. Consumers are Go, Ruby and Python, some in other repos.

1. Hotkey, type, `⏎`. I get "Version the event or add a field?"
2. **Stall.** I ask "Who reads `amount_cents`?" Paths outside the repo are refused (§12). The answer is accurate for this repo and wrong for the company. "Not found in this repo" is honest wording, but nothing says which consumers it could not see.
3. I type "old consumer gets new event" as a scenario. **Smile.** This is how I run design reviews.
4. **Then I distrust it.** §3.5 says an outcome is reasoning, not simulation. Yet the §3.2 mock puts a solid bar on "sent twice ▌deliver.rb:40". That line can prove a call exists. It cannot prove the event is sent twice. Steps link to code, but nothing covers the arrows: order, sync or async, transaction boundaries.
5. I press `X` with an empty field. A fresh session tries to disprove the claim. Excellent.
6. **Send worries me most.** The ticket (§6.1) prints "Why: queued retries are lost when Redis restarts" with no basis. In §3.2 that same cell is a guess. The mark disappears in the one document the builder reads.

## Task 2: return to a decision a month later

We chose dual writes for a table split. Someone asks in design review why we rejected change capture, and whether the reason still holds.

1. The ticket is on my laptop, in Application Support (§9.4). My reviewer cannot open it. The sent text names rejected options but not why they lost (§6.1).
2. I reopen it. Recheck (§5.4) flags the anchored lines that changed.
3. **Stall.** It watches only text already anchored. A new sixth writer to that table changes no anchor, so I see nothing. The plan does not say that counts and "not found" searches are rerun later, though they are the claims that rot first.
4. I change the parent pick. What happens to three decided children? Not stated. `dependsOn` also holds only one parent.
5. Check (§7) is strong. "Made without you" and "Test found, never passed" are the right instincts.

## Is it true?

Reading excerpts from disk (§5.1) is better than any tool I use, and the plan admits an anchor does not prove the reading. The legend does not: "the app has confirmed that the code says this." S4 passes with 10% of accepted anchors failing to support their claim. That is one solid bar in ten, on a mark designed to be trusted.

## Security notes

- Prototypes use our `read_file` (§9.3). The deny rules shown cover Claude's built-in `Read`. The plan never says our tool enforces them.
- Tickets store copies of dirty files (§9.4). §12 does not mention them, or exclude secrets.

## Missing

- **MUST: several repos in one ticket, read-only.** Every search result names the repos searched. (Task 1, step 2.)
- **MUST: separate "quoted" from "inferred", everywhere.** Solid means the excerpt itself states the claim. Conclusions drawn from code get a third mark. Scenario outcomes and flow arrows are inferred unless anchored. The mark survives into Send. Needed at task 1, steps 4 and 6.
- **MUST: a decision record I can commit.** One generated, read-only file: options, why each lost, evidence with commit, must-holds. It is a snapshot, so it does not create the second source of truth §15.3 fears. Needed at task 2, step 1.
- **SHOULD: rerun stored counts and absences** when I reopen a ticket. Task 2, step 3.
- **SHOULD: defined behaviour when a parent changes**, with children marked Recheck and multiple parents allowed.
- **SHOULD: split "assumed"** into settled by code, left to Claude, and over the limit of seven.
- **SHOULD: a rollout flow** covering old and new versions running together, backfill and rollback.
- **SHOULD: S2 and S4 on a multi-million-line, four-language codebase.**

## Cut

- **Flip** (§4.3). It writes to my files and refuses migrations, so it does nothing for my work.
- **`⌘`-click definitions** (§3.3). Text search plus asking Claude is a guess at something my editor knows. `O` is enough.
- **`⌥`-click sketch editing** (§3.4). Asking for another option covers it.

## Monday?

**Only if** the three MUSTs land. Today I would use it for a single-service design, and challenge every deciding row. I would not bring its output to a design review.
