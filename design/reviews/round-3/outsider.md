# Outside evaluation, plan v3

## Scores

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 7.8 | Starting from a live session (3.1) and a one-screen handoff (6.1) are excellent. Waiting 90 s to 3 min (10) costs it. |
| Intuitiveness | 7.6 | Columns, rows, pick (1) takes a minute to learn. Recheck, Must hold, and Correct vs Disprove take longer. |
| Performance | 7.7 | Honest budgets and S1, but contention and `claude` memory are ignored (9.2, 10). |
| Functionality | 7.6 | Covers definition through Check. Schemas and running prototypes are missing (3.5, 4.1). |
| Security | 8.4 | App-owned tools, no shell, a hostile-input spike with a hard stop (9.3, S7). No OS sandbox, as admitted. |
| Fun | 7.8 | Flipping designs, nudging and Where they differ would delight, but arrive in steps 4 and 5. |

## Two tasks

**Webhook retries.** Pleased by "open those two in Groundwork", the Spread's "added this year", and "Ask first" for Priti. Stalled at a table with one code row, wondering what to ask. Designs get suggested rows (3.4) and contracts get mandatory ones (3.5); ordinary pattern choices get none. The comment asked for pros and cons, and a junior will not know the questions.

**Denser table, bulk archive.** Pleased by nudging, What differs and focus order. But 8.3 is the best case: Storybook is running with suitable stories. The plan does not say what happens when no story or property supplies "many" or "failed". Without Storybook I get only sketches, "not for fine detail".

## Findings, most important first

1. **The trial is blocked by an unscheduled dependency.** Five engineers trial after step 3 (14), but anyone beyond "You" needs Anthropic's written confirmation (12.3). It has no step and no fallback. Ask now.
2. **Check is unproven.** "Made without you" is the first success metric (14), yet no spike measures what Check misses or falsely reports. A checker that misses things makes the metric fall and look like success. Seed 10 branches with known deviations and set bars.
3. **System design is short-changed.** Cells hold code, text, scenarios, states or jobs (9.4). A proposed table or API payload has nowhere to live: text stops at 140 characters and code must already exist. Add a labelled "Proposed" cell for a short schema or signature, and list the components each option touches. Omitting drawings is defensible; omitting shape is not.
4. **The trial cannot show what it claims.** Fifty tickets, half each way, split by size, cannot reliably detect 30% fewer reversals. "Falls over ten tickets" is unobservable when each person does five in Groundwork. Treat it as qualitative or run longer.
5. **Evidence is thinnest when choices are newest.** With no web access (12.1), "library X or Y" gives a table of "Claude · no code". Accept a pasted document as a named source.
6. **Prototypes never run** (4.1). That suits this machine, but it is comparing patches. Offer **Copy patch**.
7. **Rechecks miss uncommitted edits.** They trigger at launch or on a commit change (5.4), while agents edit the checkout constantly. Recheck before Send.
8. **Concurrency.** Two prototypes plus one Look fill all three slots (9.2), so a row asked meanwhile queues past its 15 s. Reserve a slot, and budget `claude` memory beyond the app's 300 MB.

## Does it deliver the brief?

- Pattern examples: yes, very well.
- Two-agent comparison: yes, the best idea here, but last and droppable.
- UI decisions: strong with Storybook, ordinary without.
- Architecture: partial.
- Absorbing a codebase: Spread and Explain only.

## MVP realism

Not realistic as labelled. Steps 1 to 5 are five products, and step 0 needs ticket authors, five engineers, a designer and a VoiceOver user. Call S1 to S4, S7 and steps 1 and 2 the MVP. Run S5, S6 and S8 just before their steps. Defer Export's web page, multi-repo Check and nudging. Put **Copy** in step 1, or its output goes nowhere.

## Why it would fail

Plan mode is free, already open, and asks questions too. Verified quotes fix the smaller problem (fake code), not the larger one (wrong reasoning, 13). People may not wait 90 seconds for a prettier question. The plan answers partly: terminal entry, S2's stop rule and a comparison with plan mode. It lacks a retention measure: who returns unprompted in week three?

## Contradictions and unclear passages

- "All the keys you need" (3) omits `⌘O`, `⌘L`, `⌫`, `⌥⌘` arrows and `⌃⌘G`.
- Claude's pick is hidden (3.2), but Send prints "Suggested" for undecided items (6.1), apparently including open ones.
- Export shows why each option lost (3.6); nothing records that.
- Disputed, Recheck and Check results are absent from the data model (9.4).
- "No symbols to learn" (3.2), then ●, ✕, ?, ✓.
- How the app finds Storybook is unstated.
