# Jonas, round 5 (v6)

**Usability 7.4 · Intuitiveness 6.9 · Performance 6.9 · Functionality 7.0 · Security 7.7 · Fun 7.5**

- **Usability +0.8:** visual A/B stays in the app (§3.5). Nudging a pixel still means browser tools (§20.2).
- **Intuitiveness +0.5:** textures separate by ink; the sample ticket names them (§3.3, 13).
- **Performance +0.6:** 8.3 ms scrolling and flipping, tested in S1 (§17, 19). Unproven.
- **Functionality +1.0:** Try both and picture diffs. UI review waits for R2.
- **Security +0.4:** signed record, narrower phone (§18.1, 10.2).
- **Fun +0.5:** holding a key to feel B is the thing I'd show people.

## Features
Agents strong · Several tickets strong · Diffs strong · Proof strong · Phone adequate · Memory adequate

## My MUSTs
1. **Live A/B using stories:** met (§3.5), though last in the release.
2. **Before/after pictures:** met where stories exist (§6.1, 7).
3. **Dark palette:** met on paper (§13).

No new MUST. **SHOULD:** token names in What differs; click an element to comment; half-speed replay for motion.

## Errors and fixes
- **§3.5, three options:** "the other" is undefined. Fix: hold compares with the last one viewed; `1` to `4` choose.
- **§3.5, story against screen:** a component alone can't show what a banner pushes down. Fix: prefer a page-level story; label the rest **Component only**.
- **§3.5:** nobody is said to write the variant stories. Fix: the option's agent does, from the repo's existing fixtures.
- **§3.5:** `⌥⌘→` held repeatedly is a three-finger cramp. Fix: make it rebindable and let a click-and-hold on the strip do the same.
- **§3.1 against §6.1:** drawings show "–" where the text promises **No proof**. Fix: draw **No proof**.
- **§13, high contrast:** words can't fit inside a rack core. Fix: put "2 of 5 proven" beside the name.
- **§20.1:** before/after pictures belong to no step. Fix: step 2, with "Look at it".
- **§19:** S1 doesn't test textures. Fix: ten cores at rack size, named correctly at a glance.

Nothing important got worse.

## Question 5
Right call: both depend on solid tickets, and typed rules arrive early. But they were listed as required, so the user should agree to the delay explicitly.

## Question 6
No. Start step 0. Flip and texture need pixels, not paragraphs.

**Monday: only if** step 3 has shipped. Before that it's a good backend tool.

## Mockup (read from source, not seen rendered; it was being edited)
It has character, and hold-to-flip works. Worst first:
1. **Ticket colours fail the plan's own 3:1 for marks (§18.4).** In light, buff on paper is 1.6:1, olive and blue 2.0. Fix: a 1 px ink outline round every layer.
2. **Failed looks proven:** full solid with a thin crack, squashed at rack size. Fix: packed texture, with a real gap.
3. **Pink is everywhere:** `⌘J` bar, rack reason, header, every Open row. §13 says once per ticket. Fix: keep the bar and rack reason; make the rest ink.
4. **Fake 3D:** shaded layers and an oval cap contradict "no shadows". Fix: flat, and delete the cap.
5. **Options aren't the screen.** Header, option buttons, differences, states and Why all surround them. Fix: one strip; Why appears after picking.
6. **The wipe covers the page,** so nothing in it can be clicked. Fix: flip first, wipe on request.
7. **Motion:** packing takes 550 ms and bounces; Now sweeps every 1.3 s. Fix: 180 ms without overshoot, and a slow drift.
8. **Missing:** New, Your checkout, **No proof**, loading, hover, dark and large-text states. High contrast changes only two colours.
