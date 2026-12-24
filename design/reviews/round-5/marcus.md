# Marcus, round 5, plan v6

## 1. Scores
| Category | Was | Now | Why |
| --- | --- | --- | --- |
| Usability | 7.3 | 7.8 | **I'll build it** (4.1), **Open in my IDE** (8.1) and **Land anyway** (5.4) remove three stalls. |
| Intuitiveness | 7.2 | 7.5 | Type, session or ticket (2) is easy to grasp. |
| Performance | 6.8 | 7.3 | Budgets for definition, server start and new tests (17). |
| Functionality | 6.6 | 7.1 | Run a test from its line, flaky tests named (8.3, 6.4). The debugger still waits. |
| Security | 7.4 | 7.8 | Signed record and wider **Guarded** (18.1). |
| Fun | 7.2 | 7.5 | Hold a key to flip two live variants (3.5). |

## 2. Features
- Built-in agents, several tickets, diffs, proof upfront: strong
- Phone: adequate. Safe, but thin for "control".
- Memory: adequate. Typed rules first is honest, but the first release learns nothing.

## 3. MUSTs
All three are met. No new one.
**SHOULD:** say what happens to edits I make in RubyMine: they should show as mine, and make proofs stale.

## 4. Errors
1. **6.3 against 5.3:** every proof runs each time the agent ends its turn, so whole-app proofs hog the one stack. Fix: quick proofs each turn, whole-app only once those pass.
2. **6.4 and 4.4:** a flaky line is never proven, so an old flaky suite keeps a ticket from ever being Ready. Fix: if it was flaky before the build, show that and don't count it against Ready.
3. **19:** S7 must pass before the monorepo's secrets are copied, but S4 runs its recipe in step 0. Fix: dummy secrets in S4.
4. **19 against 20.1:** S5 tests Ruby in step 1; Ruby arrives in step 2. Fix: split S5.
5. **19 against 17:** S4 passes at 60 s, but Build to agent working is 30 s. Fix: one number.
6. **20.1:** overlaps, **Catch up**, the recipe and **Run test** belong to no step. Fix: recipe and Run test in step 1, the rest in step 2.
7. **19, S5:** 70% right in Ruby needs a harder rule. Fix: no undeclared wrong answers.

**Worse:** the first release has no Inbox (20.2). Pasting a link makes that bearable.

## 5. Phone and learning memory second?
Right call: both need solid tickets and proofs first. But the user must agree to the delay.

## 6. Another revision?
No. Fix the errors above in an hour and start step 0.

## Monday
Yes to trying the first release beside RubyMine, once S5 passes.
