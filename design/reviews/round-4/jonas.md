# Jonas, round 4 (v5)

**Usability 6.6 · Intuitiveness 6.4 · Performance 6.3 · Functionality 6.0 · Security 7.3 · Fun 7.0**

## My day, first release
- **9:00.** Three tickets: an empty state, a Ruby copy fix, retries. `⌘J` across them: delight.
- **9:30. Stall.** Compact or roomy rows? Try both is [R2], and §3.4 never says what a visual cell shows. I open Storybook.
- **11:00.** The fix lands. Reverting one change without git: delight.
- **13:00.** "Look at it": yes to one picture, with no before or chosen design beside it.
- **14:30. Leave.** A colleague's UI pull request sits in Inbox; I review it in GitHub.
- **16:00. Leave.** Padding is 2 px off. Inspecting needs a browser.

## Scores
- **Usability:** `⌘J` and restored tickets (§3.1, 3.2) are excellent. Visual work leaves the app.
- **Intuitiveness:** Decided, Built, Proven explains itself (§1). Textures need learning (§13).
- **Performance:** real budgets (§17), but 16 ms frames mean 60 Hz: visible jank on a 120 Hz screen. No budget for flipping.
- **Functionality:** broad for backend; my main job is R2 or R3 (§20.1).
- **Security:** honest about full access (§18.1), careful phone rule (§10.2).
- **Fun:** a real point of view (§13), unproven.

## Six features
- **Agents: strong.** Steer, rewind, your own set-up (§4).
- **Several tickets: strong.** Rack, overlaps, Catch up (§5).
- **Diffs: adequate.** No before/after pictures (§7).
- **Proof: strong.** Fails first, then sealed. Visual proof is thin (§6.1).
- **Phone: adequate.** Safe; no visual A/B.
- **Memory: adequate.** Tidy; unclear how a visual pick becomes a rule.

## Section 3.5: can I feel A against B?
Flipping in place is right; side by side hides 4 px. But:
1. **`←` `→` belong to the running page** (menus, sliders, inputs). Hold a modified key to see the other, release to return.
2. **Same scroll isn't same state.** Mirror input to both, or replay a short interaction. That also compares motion; add half speed.
3. **Recordings can't be felt**, and on a one-stack repo they are the normal case. Render the component's **story**: both live, no stack. The plan never mentions stories.
4. **States missing:** loading, hover, focus, dark, 200% text.
5. **"Row 48 → 36 px" needs its token**, or **not a token**.
6. **Picking discards the other.** Keep it until landing. I often want A's header with B's rows.
7. **Three options** have no answer. Number them, flip any pair.
8. **WebKit only** (§15.1). Offer **Open both in browser**.

## Section 13: eight hours?
In light, probably: quiet page, one loud colour, ruled tables. In dark, not as written. Before the mockup:
1. **The core changes direction:** vertical in the prose and ticket, horizontal in the rack drawing (§3.1). Go vertical, about 20 × 40 pt. Above eight rows, thin the layers.
2. **Four textures at 5 pt turn to grey mush.** Separate them by ink coverage too: roughly 0, 20, 55, 100%, snapped to pixels. Draw crack, Recheck, stale, **Now** and queued.
3. **Rows without a proof never turn solid**, so a Ready ticket looks unfinished. Give them a finished look.
4. **Ticket colours collide.** Salmon and brick rose sit near survey pink and ochre deletions; moss and lake blue near blue-green additions. Drop salmon and rose; try lilac, buff, lake blue, olive, umber, grey-violet. Never tint diff rows by ticket.
5. **Six colours can't identify hundreds of landed tickets** in the margin (§8.1). Colour active ones; make landed ones neutral.
6. **Dark breaks the diff:** blue-green additions on blue-green slate. Use neutral slate, with lighter tints, not "a step deeper".
7. **Pink is a mark, not text.** A typical fluorescent (#FF2E93) on chalk is about 3.1:1. One pink block per ticket, dark words. Selection stays neutral.
8. **No numbers.** Start with text 13, dense labels 11.5 minimum, code 12.5/19, titles 20 wide, rows 28, 4 pt grid. Confirm GPUI can set a width axis, or ship fixed cuts.
9. **Building must look alive:** slow drift in the **Now** layer only. Packing 180 ms, ease-out. Flips instant, never faded.

Mock both modes: rack plus ticket, visual decision, diff, phone, ten cores at actual size.

## First release
Enough for Ruby, not UI; too much to build.
- **Earlier:** thin Try both (two stories, flip, pick), step 4.
- **Later:** phone Start and Tell; learned memory (typed rules first).
- **Out:** scenario tables, "By meaning".

## Missing
- **MUST:** live A/B in the first release, using stories.
- **MUST:** before/after pictures in UI diffs and "Look at it".
- **MUST:** a dark palette where diffs and tickets stay distinct.
- **SHOULD:** click an element to comment; tokens; same-state replay; 120 Hz; Increase Contrast; Figma frame beside the build.

## Errors
- §3.1: Retry is **Stuck** in the rack, **Building** on the page.
- §3.2: "no other panels", but Activity, Memory, Recipe and Inbox have no home.
- §13 leaves running options unmarked; §3.5 says [R2].
- §13 puts the core in the editor margin; §8.1 shows only colour.
- §20.2 calls tests covered in the first release; §20.1 puts the test list in the second.

## Cut
Tinted Dock icons, the 12-month pattern count.

## Plan or product?
Performance and Fun need a prototype: S1 should test flipping and textures. A plan can raise the other four.

**Monday: only if** I can flip two live variants without leaving.
