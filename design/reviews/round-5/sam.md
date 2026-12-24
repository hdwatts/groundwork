# Sam, round 5 (plan v6)

## 1. Scores

| | v5 | v6 | Why |
| --- | --- | --- | --- |
| Usability | 7.4 | 7.9 | Answers return as rows (3.6), queue wait is visible (3.1), one Mac notification |
| Intuitiveness | 7.1 | 7.5 | Type, talk or ticket (2); Explain everywhere. Still many states. |
| Performance | 7.2 | 7.4 | Some timings measured; navigation and stack swap budgeted (17) |
| Functionality | 6.7 | 7.4 | Handover, review and replies exist, but only from step 4 |
| Security | 7.5 | 7.9 | Signed journal, narrower phone, Guarded covers proofs (18.1) |
| Fun | 7.7 | 7.9 | Hold to flip between two live options (3.5) |

## 2. Features

- Built-in agents: **strong**
- Several tickets: **strong**, now in step 1
- Diffs: **strong**
- Proof: **strong**
- Phone: **adequate**. Safe, and enough between meetings.
- Memory: **adequate**. Typed rules only until step 6.

## 3. My MUSTs

- **Colleagues answer without the app:** met (3.6), second release.
- **Hand a ticket over:** met (9.1), second release.
- **Usage before and during:** mostly met (4.1, 17). "What is left" is still an assumption, and no screen lets me set the cap.

No new MUST.

## 4. Errors, and what got worse

1. **5.3, worse:** "On top of it" is gone, and pull requests are now the default. **After it** may wait a day for review. Fix: say when it starts, and offer to start from the other branch.
2. **18.1, worse:** Guarded is offered first for any text I didn't write. Most of my tickets are Linear issues, so that is nearly always, and Docker commands then ask. Fix: exempt issues written by my own team.
3. **9.1:** Hand over commits the ticket file, but doesn't mention unfinished code changes. Fix: commit those too.
4. **9.1:** Nothing says what happens to my copy afterwards, so two agents could continue it. Fix: mine stops and reads **With Dana**.
5. **4.1 and 17:** a cap can be reached but not set. Fix: put it on the Build screen.
6. **17 and 19:** the budget is 30 s from Build to agent working, but S4 passes at 60 s. Fix: use one number.

## 5. Phone and learning memory in the second release

Right call: colleagues and handover matter more to me. But the user listed both as required, so they should agree to the delay explicitly.

## 6. Another revision?

No. Fix the six lines above and start step 0. S2 and S3 will teach more than a v7.

## Monday

**Only if** it's the second release: that is when my team can act without me in the room. I'd use the first release for my own tickets from step 2.
