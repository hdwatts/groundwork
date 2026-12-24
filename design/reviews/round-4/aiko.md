# Aiko: round 4, plan v5

## My day, three tickets
- **Morning.** The rack reads as words: "2 of 5 proven, 1 failed. Needs you: stuck." `⌘J` puts me on the exact row, in any ticket, and nothing steals focus (3.1, 18.4). **The best thing here.**
- **Deciding ticket A.** At 200% the table shows one column at a time (18.4). I must remember option 1 while hearing option 2. I need one *question* at a time, with every option's answer. Stall.
- **Building B.** The Build screen names my permissions. Good. Nothing says VoiceOver can read the terminal, logs or Activity. I switch to Terminal.app.
- **Reviewing C.** Changes under decision headings are ideal for heading navigation. Putting it beside Code needs an `⌥`-click (3.2). I don't click.
- **Fixing by hand.** Depends wholly on S1. If the editor is silent, I'm in VS Code.
- **Train.** My Mac is a laptop. Lid shut, the phone says **Last seen 9:42** (10.4). If the connection drops mid-build, section 17 has no row for it.
- **Afternoon.** Debugging, browser tools and a colleague's PR all send me elsewhere (20.2).

## Scores
| | | |
|-|-|-|
| Usability | 6.3 | `⌘J` and the keyboard flow are excellent. Zoomed tables, terminal and split view are unresolved (3.2, 18.4). |
| Intuitiveness | 6.7 | Decided, Built, Proven explains itself. Cores, textures and faces need learning (3). |
| Performance | 6.8 | Real budgets with a regression gate (17). None is measured with VoiceOver on; no lost-network behaviour. |
| Functionality | 6.7 | Ticket to merge is covered. Debugger and PR review wait for R2 (20.2). |
| Security | 7.4 | Honest about full access (18.1), strict phone rule (10.2). Fences bind file tools, not a shell. |
| Fun | 6.6 | A failing test turning solid would please me, if I'm told as well as shown (13, 18.4). |

## The six features
- **Built-in agents: strong.** Steer, stop, rewind, and my own set-up (4).
- **Several tickets: strong.** Rack, `⌘J`, overlap warnings and turns on one stack (3.1, 5).
- **Diffs: strong.** By reason, each change placed once, file list available (7). S8 must prove it.
- **Proof upfront: strong.** Fails first, sealed, run by the app (6).
- **Phone: adequate.** Safe, and a web page is something VoiceOver handles well. Useless with a closed laptop (10.4).
- **Memory: adequate.** Small, editable, visible (11). Benefit unproven until S10.

## Missing
- **MUST: high contrast.** The plan never mentions it. Section 13 offers "mid-strength" tints and muted syntax colours. Honour Increase Contrast; state minimum ratios, and let me replace texture with words.
- **MUST: terminal, logs and Activity readable by VoiceOver**, tested in S1 beside the editor.
- **MUST: a row-by-row table view** at high zoom and for VoiceOver.
- **MUST: a keyboard route for everything**, including split view and rack order, which decides who builds next (5.3).
- **MUST: a VoiceOver pass on every release.** S1 runs once; step 5 requires only S7.
- **SHOULD: a Network lost state** with safe resume, and a list of what works offline.
- **SHOULD:** control over how much is announced; text beyond 200%; a non-condensed type option.

## Contradictions and errors
1. **16.4** says one interface test covers "what VoiceOver will say". A tree is not speech: order, focus and verbosity differ. Source 10 also marks asserting on the tree as unconfirmed, yet 15.1 uses such tests as a deciding reason for GPUI.
2. **18.4** promises never colour alone. The editor margin (8.1) is a strip in the ticket's colour, with no words.
3. **4.3** fences agents out of your checkout. **5.1** offers building in your checkout.
4. **4.4** shows **Ready** when proofs pass. **5.4** says Ready means against today's main, but that check runs only after Land is pressed.
5. **10.2** says everything but Tell is a choice from a list. **Ask** is free text.
6. **6.4** writes tests from the Shape at step 2. Shape arrives at step 4.
7. **20.2** marks tests as done in the first release; the test list is R2.

## First release
Enough for my small and medium tickets, not a full day. Too much to build.
- **Earlier:** accessibility checks in every step; a basic debugger, or an honest hand-off to one; basic PR review.
- **Later:** pull-request-environment proofs, scenarios, find by meaning, phone starting builds, automatic memory learning. Keep typed rules and a phone that views, picks and stops.

## Cut
Condensed type. The margin strip as the only cue.

## Plan or product?
- **A better plan raises** Usability, Intuitiveness and Security, by fixing the MUSTs and errors above.
- **Only a product raises** Performance and Fun beyond about 7.5.
- **Functionality:** some of each.

## Eight hours of section 13?
Not as written. Ruled lines and little motion suit me. But fine dots against hatching will shimmer or vanish at my acuity, condensed type is hard to read, and salmon, brick rose and survey pink sit too close together when pink alone means "needs you". Drawn large, with real contrast and words, I could like it.

## Monday
**Only if** S1 passes with a daily VoiceOver user, including the terminal, and high contrast and the row view exist. The S1 commitment to abandon GPUI if VoiceOver fails is why this isn't a no.
