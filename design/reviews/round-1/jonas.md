# Jonas, design engineer: round 1

| Category | Score | Why |
| --- | --- | --- |
| Usability | 7.0 | Blink and `⌥`-click are the right gestures (3.4), but I can't refine a prototype once it is flipped (4.3). |
| Intuitiveness | 7.6 | One table, two gestures (1). Sketch, prototype and flip are three kinds of "variant", and I have to learn which one to trust (3.4, 4). |
| Performance | 7.2 | Good native budgets, with a spike and fallbacks (10, S1). No budget for drawing or redrawing a sketch, which is the wait I'd feel most. |
| Functionality | 5.8 | Sketches are lookalikes (3.4), whether they look right is an open question (16.4), and the real thing is first to be cut (15.1). |
| Security | 7.9 | Sketches have no network or app bridge (12). Flip's rules are careful (4.3). Startup tool check is still [A]. |
| Fun | 7.7 | Blink made me grin. The app's own type, colour and motion get almost no design (3.2). |

## Task 1: row density for the invoice list

I want comfortable against compact, with our table component and ugly real customer names.

1. I type the request and press `⏎`. "How dense are the rows?" arrives with sketches. States as rows is excellent. **Smile.**
2. The cells are pictures of a full-width table squeezed into a third of the window. I'm judging 4 px of row padding, and the plan never says whether a picture is scaled, cropped or 1:1. **Stall.**
3. `Space`, hold `B`. Instant swap in the same position is how I compare frames in Figma. **Big smile.** But with three options, which one is "the neighbouring option"? If I've scrolled to row 40, does B open at row 40? If a text field in the sketch has focus, does `B` type a "b"? Not covered.
4. I look closer. It's hand-written HTML that has read our styles. Our real table and focus ring aren't in it. The names are invented, so nothing wraps the way "Österreichische Beteiligungsverwaltung" does. I'm choosing between drawings. **This is where I lose trust.**
5. `P`, then `F`. Now it's real: my dev server, my data. `⌃⌥→` does nothing useful, because Rectangle uses `⌃⌥←/→` to tile windows. Only the panel hotkey is rebindable. **Annoyed.**
6. I quit Rectangle. Files are written in 200 ms, then hot reload runs, and some edits will reload the page and lose my scroll position and selection. Small differences vanish in the gap.
7. Compact needs 2 px more. `⌥`-click works only in sketches. I edit the file myself, and the strip says **1 edited · Keep / Restore**. My tweak never gets back into option B or the ticket. **Dead end.**

## Task 2: detail drawer, slide or expand in place

This decision is motion.

1. Rows are states, and motion happens between states. No picture can show it. I have to open each one.
2. Live, I can click through both. No replay, no slow motion, and blinking mid-transition is undefined.
3. I pick the drawer. The ticket says "Design: sketch-2.html" (6.1). Nothing tells the builder which of our components that maps to, or the duration and curve. I expect copied sketch markup, not our `<Drawer>`.
4. Check (7) needs an anchor in code for **Kept**. "Looks like the sketch" can't be anchored, so my decision will read Unclear or be judged from class names.

## Can I feel the difference between A and B?

In a sketch, yes, but it isn't my product. In Flip, it is my product, but I can't feel it cleanly.

## Missing

**MUST**
1. **Variants made from our real components.** Storybook or the dev server is already running, so let a cell show a variant rendered there, with my data. That respects "never starts your stack". Otherwise, say so on the cell.
2. **A fidelity spike with a pass bar.** None of S1 to S6 tests this. Suggested bar: designers mistake it for the real app in most pairs. If it fails, Flip moves ahead of sketches.
3. **Refine a flipped prototype.** "2 px more" must update option B and reach the ticket.

**SHOULD**
- Capture what I see while flipped into the cell, so real screens replace drawings and Check can put built beside chosen.
- Blink keeps scroll, state and focus, works while the sketch has focus, and lets me choose the pair.
- Component names and tokens in the ticket next to the sketch.
- Width and dark mode as rows, and 1:1 pictures or a crop I set.
- My own image or Figma frame as an option column. `E` fills only a cell.
- Time targets for first sketch and redraw. Rebindable flip keys.

**NICE**
- Replay and quarter speed for transitions.
- A page on Groundwork's own craft: typeface, scale, contrast, easing. "180 ms" (3.2) has no curve, and nothing says it can be interrupted.

## Cut

- `⌘`-click definitions opening cards (3.3). `O` opens my editor.
- `◆` on visual decisions until I've opened the options.
- Don't cut Flip first. Cut flow replay (3.5) before it.

## Monday

**Only if** variants use our real components and I can refine what I flip. For a purely visual ticket today, I'd still make two branches and two browser tabs.
