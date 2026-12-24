# Aiko, round 2

| Category | Last | New | Reason |
| --- | --- | --- | --- |
| Usability | 5.0 | 7.4 | Focus, announcements and 200% text are defined (§12.4). New key conflicts (§3.2, §3.4). |
| Intuitiveness | 6.6 | 7.0 | "Looking / Done / Stopped" is clear. Five states, four marks, more letter keys (§2.1, §3.2). |
| Performance | 6.5 | 7.5 | VoiceOver is in the benchmark (§10); questions queue offline (§11). All still targets. |
| Functionality | 6.2 | 7.5 | What differs and Elements give me a way into UI decisions (§3.4). |
| Security | 7.6 | 8.0 | One set of tools, controlled by the app (§9.3). Previews add a stated risk (§12.1). |
| Fun | 6.3 | 7.2 | Hearing "Header 44 → 56 px" beats guessing at pixels (§3.4). |

## Task 1 (new): checking a colleague's branch from home

The ticket is a pasted plan. I press `C` and choose his branch; nothing is checked out (§7). "Rows are deleted after 7 days, elsewhere: not found" would have taken me an hour of listening to find. I smile.

My network drops: "Offline · 2 queued", then it runs by itself.

Two stalls:

- I'm reading at 200% and press `⌘0` to return to normal size, as in every browser. It opens **Tickets** (§3.6).
- §12.4 says the *table* shows one option at a time when space runs out. Nothing covers Send or Where they differ.

## Task 2: choosing an account switcher menu

Storybook is running. I open a preview and Tab into the menu. `↓` works. `→` should open the submenu, but `→` also means "next design" (§3.4). `B` should jump to "Billing", but `B` swaps designs. Only *typing* is exempted, and only `⌘B` is offered instead. `Esc` should close the menu; does it close the view? The feature that invites keyboard testing takes the keys I'm testing.

**What differs** is the best addition in v2. But its examples are pixels. I need role, name and focus order.

The one-line state description has no stated mark (§3.4). For me it *is* the picture. If Claude wrote it and it's wrong, I can't tell. Principle 3 promises I can.

I pick `2`. "Picked. Next…" is spoken (§12.4), but focus has already moved, and whether Claude agreed is not in the announcement.

## Worse than last time

- **The switch to turn off single-letter keys is gone.** v1 had it; v2 says only that shortcuts "can be changed" (§3). There are more letters now, and VoiceOver's Quick Nav uses letters and arrows.
- **The trial runs before designs exist** (§14), and S8 judges previews by eye. The VoiceOver test covers the table, not the screens I doubted most.

## Missing

- **MUST: when focus is inside a design, every key belongs to the design**, with one modified key to get out. *The submenu.*
- **MUST: one switch that turns off single-letter keys**, with modified equivalents. *Quick Nav.*
- **SHOULD: `⌘0` resets text size.**
- **SHOULD: mark state descriptions, and build them from the page where possible.**
- **SHOULD: role, name and focus order in What differs.**
- **SHOULD: a VoiceOver user in S8.**
- **SHOULD: speak "Claude agreed" or "Claude preferred 1" with the pick.**
- **SHOULD: say how Send and Where they differ behave at 200%.** Pictures too: `⌘+` scales text only.
- **NICE: the Record as accessible HTML**.

## Cut

- **Matches (`U`)**: an incomplete answer; `O` goes somewhere better.
- **Cropping designs around the difference**: magnified, a crop has no context.

## After reading DECISIONS.md

I accept K1 (Flip cut), K5 (step lists), C11 (S1) and R35 (linear view). R8 counts rebinding as enough. I disagree: it answers `⌃⌥`, not letter keys. C7 closes "[picture]" for access, but not for truth, until descriptions carry marks. Scores unchanged.

## What holds each category back

| Category | Limit | Fixable by |
| --- | --- | --- |
| Usability | Key ownership in designs, letter keys, `⌘0` | Plan, to about 8. Beyond that, S1. |
| Intuitiveness | Number of states, marks and keys | Mostly building: first-use tests |
| Performance | Unmeasured waits, and VoiceOver on a custom grid | Only building: S1, S2 |
| Functionality | Whether previews and descriptions can be trusted unseen | Plan for the marks, then S8 |
| Security | Reliance on Claude Code's flags; previews run in Storybook | Only building: S7 |
| Fun | Whether it sounds good at speed | Only building |

## Next Monday?

**Yes for backend decisions and Check**, if S1 passes with a real VoiceOver user. **UI decisions: only if** the design gets its own keys back.
