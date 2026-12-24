# Jonas, design engineer: round 2

| Category | Last | New | Why |
| --- | --- | --- | --- |
| Usability | 7.0 | 7.6 | I can refine a preview now (3.4), but "2 px more" costs 15 s (10). |
| Intuitiveness | 7.6 | 7.9 | Each design says whether it is real or drawn (3.4). Arrow keys conflict inside designs. |
| Performance | 7.2 | 7.2 | Honest wait targets (10), but redraws are slow for design work. |
| Functionality | 5.8 | 7.0 | Real components, component names in the ticket, fidelity spike (3.4, 6.1, S8). Can't vary a component's insides. |
| Security | 7.9 | 8.1 | One enforced boundary, tested by S7 with a stated response (12.1, 13). Preview changes after the first look run unseen. |
| Fun | 7.7 | 7.7 | What differs is lovely. My part ships last (15.1). |

## Task 1 (new): status filter, combobox or chips

1. Storybook is running. Two previews appear, actual size, with our focus ring. **Smile.**
2. `Space`. I press `→` to move along the chips. Does the chip move, or does Groundwork switch options? Only typing has an exception. **Stall.**
3. I type "pai", open the list, press `B`. "State, scroll position and focus carry over." How? These are two React trees with different components. An open combobox has no equivalent among chips. It isn't marked **[A]**, and no spike tests it.
4. **What differs** suits two similar headers. For a combobox against chips, everything differs. Nothing says how that list is ranked, and "cropped around what differs" fails the same way.
5. I pick chips. The ticket names components, props and tokens. **Big improvement.**

## Task 2 (repeat): row density

1. Compact means changing padding **inside** our `<DataTable>`. A preview can't change an existing file and only imports our components. With no density prop, Claude must override styles or copy the component. The header would still say "your real components", and the ticket could name a prop that doesn't exist. **Trust wobbles.**
2. "2 px more", wait 15 s, "1 px less", wait 15 s. Devtools does this with an arrow key. **Annoyed.**
3. I send. The preview folder is emptied, so the live design is gone just as building starts. Check shows my chosen picture, but no picture of what was built.

## New problems

- **Isolation.** Flip was the only way to see a variant inside the whole page with my data. DECISIONS says the loss is "listed in the plan". I can't find it.
- **Designs may never ship.** They are step 5, after a trial with no designs in it, and "if features miss that bar, we stop there" (14).
- Principle 5 says no existing file changes, but `.git/info/exclude` is an existing file.

## DECISIONS.md (read after scoring; no score changed)

- **Cutting Flip: accepted.** Swapping without a reload is better.
- **Hidden pick for everyone (R17), replay later (R33): accepted.**
- **Built beside chosen (R32): not accepted.** I asked for two pictures, not Claude's judgement.
- **Approval once per ticket: accepted** for my sanity, but show a quiet "source changed" link.

## Missing

**MUST**
1. **Say what a preview does when the change is inside a component.** Label it "Modified copy of DataTable", and put the changed values in the ticket.

**SHOULD**
- Nudge spacing, size and colour tokens directly on the selected element, instantly, with no Claude. Write the values into the option.
- Keys belong to the design while focus is inside it, with one key to leave.
- Promise only scroll and matching fields on swap, and test it in S8.
- Rank What differs, and say "Different structure" when matching fails.
- A built picture beside the chosen one in Check: paste it, or render the built story.
- A small design trial after step 5.

**NICE**
- Keep previews until Check. Duration and easing in What differs.

## Cut

State carry-over as written.

## What holds each category back

| Category | The one thing | Fixable by |
| --- | --- | --- |
| Usability | No direct nudge | Plan |
| Intuitiveness | Who owns the keys inside a design | Plan |
| Performance | Whether Claude's waits and one-frame swaps hold | Only building (S2, S8) |
| Functionality | Changes inside a component | Plan, then S8 |
| Security | Whether the tool boundary and preview import check hold | Only building (S7) |
| Fun | How it feels in the hand | Only building |

## Monday

**Only if** step 5 exists, S8 passed, and modified components are labelled. Before that, no.
