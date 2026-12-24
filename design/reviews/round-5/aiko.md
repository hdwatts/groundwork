# Aiko: round 5, plan v6

## Scores
| |v5|v6| |
|-|-|-|-|
| Usability | 6.3 | 7.0 | Question-at-a-time tables, keyboard split view, Open in my IDE (18.4, 3.2, 8.1). Editor still doubtful for me. |
| Intuitiveness | 6.7 | 7.0 | Three ways to work, Explain anywhere, named textures (2, 3.3, 3.4). |
| Performance | 6.8 | 7.1 | Budgets run with VoiceOver on; Offline is defined (17). |
| Functionality | 6.7 | 6.8 | Honest hand-offs. Debugger and reviews still wait (20.2). |
| Security | 7.4 | 7.8 | Signed record, narrower phone, fuller Guarded (18.1, 10). |
| Fun | 6.6 | 6.6 | Better drawn, but the new showpiece, flipping, gives me nothing (3.5). |

## Six features
Agents strong. Several tickets strong. Diffs strong. Proof strong. Phone adequate: safe, second release. Memory adequate: typed rules first, learning later.

## Earlier MUSTs
All five are answered on paper: high contrast, terminal and logs, row-by-row tables, keyboard routes, a VoiceOver pass each release.

**Remaining MUST: an editor I can use.** Section 15.1 now admits text is exposed line by line without character positions, and only as an excerpt above 1 MB. I can't fix a typo without hearing the character under the cursor.

**New MUST: Try both without sight.** v5 listed measured differences ("Row 48 → 36 px"). v6 dropped them. Flipping pictures has no equivalent for me.

## Errors, with fixes
1. **3.5, worse than v5:** restore **What differs** as text, including roles, names and focus order. Add a press-to-switch alternative to holding `⌥⌘→`.
2. **3.5:** the narrow and keyboard-only states were dropped. Put them back beside large text.
3. **19, S1:** 18.4 says S1 tests logs and Activity; S1's list omits both. Add them.
4. **19, S1:** "reading, editing and picking" is vague. Add: move by character and word, hear selection and errors, edit a file over 1 MB.
5. **19, S5:** it measures Ruby navigation at step 1, but Ruby arrives at step 2 (20.1). Split S5 or move Ruby's half.
6. **18.3 against 18.4:** nobody else may install it before Anthropic agrees, and colleagues' builds start at step 4, yet a VoiceOver user tests every release. Say they test in person on your Mac until then.

## Phone and learning memory second?
Right call: a sound desk tool matters more and typed rules cover the start. But the user called both required, so they should agree to the delay explicitly.

## Another revision, or step 0?
No more revisions. Make these one-line fixes and start step 0.

## Monday
**Only if** S1 passes with a daily VoiceOver user editing by character, and What differs returns.
