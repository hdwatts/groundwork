# Jonas, design engineer: round 3

| Category | Last | New | Why |
| --- | --- | --- | --- |
| Usability | 7.6 | 8.0 | Nudging is instant and ends in the ticket (3.4, 6.1). |
| Intuitiveness | 7.9 | 8.0 | Plain speakers replace symbols (3.2). Nudge focus is unclear. |
| Performance | 7.2 | 7.5 | One-frame nudge (10), unproven until S8. |
| Functionality | 7.0 | 7.2 | Reaches inside components, but not new arrangements or awkward data. |
| Security | 8.1 | 8.4 | No Claude code in my Storybook (12.1), tested by S7. |
| Fun | 7.7 | 7.9 | Nudge is what I'd show people. |

Holding each back: one thing, and only building can fix each. Usability: nudge accuracy. Intuitiveness: focus in practice. Performance: real waits. Functionality: story coverage. Security: S7. Fun: feel.

## Task 1 (new): wrap or truncate long customer names

I need "Österreichische Beteiligungsverwaltung" in the invoice header. Storybook's docs say values set by address allow only letters, numbers, spaces, underscores and dashes, and drop the rest. **Many** needs 500 rows, and **Failed** needs a story that fails. If I have no such story, the plan doesn't say what the cell shows. v2 let me paste sample data. **Stall.**

## Task 2 (repeat): row density

`⌥⌘→`, "48 → 36 px", nudge to 40, `2`. The token lands in the ticket. **Big smile.** My round 2 MUST, solved.

## Errors and things made worse

1. **Data in designs** (above).
2. **Fonts.** The web view fetches only from Storybook (12.1). Stories that load fonts or images from a CDN will show fallbacks, and I'd judge the wrong type without knowing. Say when something was blocked.
3. **Nudge scope.** One row, or every row? One use of `space-3`, or the token everywhere? Not stated.
4. **Arrow keys.** "Every key belongs to the design", yet after `⌥`-clicking inside it, arrows change values.
5. **Table pictures are scaled again.** 4 px of padding is invisible at 30%. DECISIONS X3 lists me as wanting crops cut. I objected to cropping when structures differ, not to actual size.
6. **Sketch fidelity is no longer tested.** S8 now covers only stories, yet sketches carry every new arrangement.

## DECISIONS.md (read after scoring; no score changed)

Accepted: existing stories instead of written ones, and H17. Not accepted: X3's attribution.

## Missing

- **MUST:** nothing a document can give me.
- **SHOULD:** items 1 to 4, as S8 test cases. Show **No story** in a state that has none.
- **NICE:** easing in What differs. **Cut:** nothing.

## Another revision, or the first spike?

**Build the spike.** Fix nudge scope and arrow focus in a sentence each, without another review round. The rest are facts about real Storybooks. Run S8 first for my part: three repos, real names, CDN fonts, 500 rows.

## Monday

**Only if** S8 passes and step 4 exists. Then yes, for tuning existing components.
