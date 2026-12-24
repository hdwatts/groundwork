# Aiko, round 3

| Category | Last | New | Reason | Held back by |
| --- | --- | --- | --- | --- |
| Usability | 7.4 | 8.0 | No letter keys; designs own their keys (§3, §3.4). Undo is missing. | Plan: undo. Then S1. |
| Intuitiveness | 7.0 | 7.8 | "Claude, no code" needs no legend (§3.2). Broken in two places. | Plan: those two. Then first use. |
| Performance | 7.5 | 7.5 | Nothing new is measured (§10). | Only building |
| Functionality | 7.5 | 7.6 | Nudging works by keyboard. Real components cover fewer cases (§3.4). | Only building: S8 |
| Security | 8.0 | 8.2 | Nothing generated enters my repo (§12.1); S7 tests it. | Only building: S7 |
| Fun | 7.2 | 7.5 | Changing padding by keyboard, instantly. | Only building |

## Task 1 (new): fixing cramped table rows

`Space`, `⌥⌘→`, "Row 48 → 36 px". I choose the row from the list and nudge it with arrows. No design tool has offered me that. But no spoken value is promised after each nudge (§12.4).

## Task 2: retry bug, then Check

I start a Look and answer mail. Rows are announced, but **Done** and **Stopped** aren't. In Check I press `⌫` on the wrong file.

## Errors

1. **Undo and stop have vanished.** v2 had `⌘Z` and `⌘.`. v3 mentions neither, and DECISIONS.md doesn't list them as removed. `⌫` still strikes lines and moves files.
2. **The speaker rule is broken.** §3.2: a bare file and line "means that you are looking at the code itself". Yet scenario steps (§3.5) and **Made without you** (§7) show Claude's statements with only a file and line. By ear, that line is my only cue.
3. **§8.3 step 4 chooses on false evidence.** It rejects a sketch because focus skips the table. That focus order belongs to HTML which is never sent. In a sketch, make it a Must hold instead.
4. **"Every key belongs to the design"** (§3.4) also swallows `⌘+` and `⌘K`.

## Missing

- **MUST:** undo and stop, written down.
- **SHOULD:** speak nudged values, Done and Stopped.
- **SHOULD:** What differs between chosen and built designs at Check. Today "you" judge two pictures (§7), and I can't.

## Worse

Undo, and real components for new arrangements: those are now sketches unless I have a story written myself. A fair trade. I'd cut nothing.

## DECISIONS.md

I accept H12, Q1, Q2, X1 and X3. Scores unchanged.

## Another revision, or the first spike?

**Build the spike.** The errors above are a few lines each; fix them in place, without another review round. I need to know whether a custom AppKit table reads well at VoiceOver speed. No document can say.

## Next Monday?

**Yes for backend decisions and Check**, if S1 passes and undo is back. **UI decisions: only if** S8 passes with its VoiceOver user.
