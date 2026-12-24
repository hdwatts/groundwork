# Priya: round 5, plan v6

## 1. Scores

| Category | v5 | v6 | Why |
| --- | --- | --- | --- |
| Usability | 7.4 | 7.7 | Sessions grow into tickets (2). Open in my IDE (8.1). Reviews still leave until R2. |
| Intuitiveness | 7.2 | 7.5 | Ready is defined (4.4), Explain works everywhere (3.4). Many marks to learn (13). |
| Performance | 7.2 | 7.5 | Budgets for definition and server start (17), some measured timings (5.2). |
| Functionality | 7.0 | 7.5 | Repo records, hand-over, honest navigation. Staged and multi-repo work is R3. |
| Security | 7.6 | 7.9 | Signed journal, wider Guarded, narrower phone. S6 and S7 must prove it. |
| Fun | 7.7 | 7.8 | Flipping live options in place (3.5). |

## 2. Features

- Built-in agents: **strong**
- Several tickets: **strong**
- Diffs: **strong**
- Proof upfront: **strong**.
- Phone: **adequate**.
- Memory: **adequate**. Typed rules only at first.

## 3. My MUSTs

1. **Team-readable decision record: met** (9.1), in R2. Colleagues join then, so the timing is right.
2. **Recheck after landing: mostly met** (9.2). One flaw remains, first below.

None new.

## 4. Errors and fixes

- **9.2:** evidence is code from before the build, and the build often changes that code. Records could read **Changed since** the day they land. Fix: at landing, anchor the pick to the landed lines, and keep the old evidence pinned to its commit.
- **9.1:** records start in step 4, so decisions landed in steps 2 and 3 have none. Fix: allow **Keep the record** on landed tickets.
- **10.2, 10.3:** the phone can say yes to a picture, which makes a layer solid, but only a pick is said to need Face ID. Fix: require it for both.
- **19:** S7 must pass before the monorepo's secrets are copied, but S4 runs its recipe in step 0. Fix: use dummy secrets in S4.
- **19, 20.1:** S5 tests Ruby navigation in step 1; Ruby arrives in step 2. Fix: split S5.
- **3.4:** **Old and new together** still has no matching proof. Fix: suggest main's existing tests against the new schema.

**Worse:** Try both makes a large first release larger.

## 5. Phone and learning memory in the second release

Right call: both act on decisions and proofs, which must be trustworthy first. The user should confirm it, because they called all six required.

## 6. Another revision?

No. Fix the lines above and start step 0.

## Monday verdict

**Only if** the 9.2 anchors are fixed. Then yes, from the second release, for feature tickets.
