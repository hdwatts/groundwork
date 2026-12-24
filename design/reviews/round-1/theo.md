# Theo, junior engineer, round 1

| Category | Score | Why |
| --- | --- | --- |
| Usability | 6.5 | One table for everything (1.2) is manageable, but a dozen keys (3.2) and no visible buttons for most. |
| Intuitiveness | 5.5 | No first-run experience in the plan. I must work out Row, Option, Decision, `◆`, `◇`, `░` and "assumed" myself (3.2, 5.2). |
| Performance | 7.0 | Budgets, a test rig and fallbacks (10, S1), but every number is a target, and the first decision can take 45 s. |
| Functionality | 6.5 | Finds decisions well on paper. Doesn't help me understand a vague ticket or a word I don't know (2.1, 15.3). |
| Security | 7.5 | Read-only exploring, nothing sent without my Enter (12). Flip runs AI code on my say-so (4.3); I can't judge that. |
| Fun | 7.5 | Spread (3.3) and "Made without you" (7) are what I'd show a friend. |

## Task 1: a vague ticket

The ticket: "Let users turn down notification emails, they're getting too many."

1. `⌃⌥Space`, paste, and two buttons: Look and Send. Good, only one is for me.
2. I wait up to 45 s. I see a pulse, not what it's reading. I'd learn from watching where it looks.
3. Three open decisions, costliest to reverse first (2.1). So the scariest comes first: "Where do preferences live?" with "JSON column" and "Preferences table".
4. `Space` on **In this repo**. **I smiled.** Real code, important lines lit. This normally takes me an afternoon and an awkward Slack message.
5. Then I stall. Which pattern is the *old* one? Spread puts the "clearest" example first (3.3), not the current one. Exploring only has Read, Grep and Glob (9.3), so it can't see git history. I've been told off for copying a legacy pattern, and this could help me do it again.
6. A cell says "Needs a backfill". A what? The ask field makes a **Row**, answered for every option, in 140 characters. "What's a backfill?" isn't a question about options. Chat is left out (15.3). So I leave for a browser and lose the thread.
7. The real question isn't technical: does "turn down" mean a daily digest, or an off switch per type? That's for our PM. I can pick, press `D`, or leave it open, and all three end with someone guessing. An open decision is sent as Claude's pick (6.1). There's no way to say "I need to ask someone". Always being able to send (1.3) makes it easy to skip the question I was afraid to ask.
8. On the others there's a `◆`. I'm going to press the number with the `◆`. Every time. Section 16 says the pick is visible first "because juniors gain from it". I gain a finished ticket, not a reason I could give in review.
9. The Send screen is great. "Why" and "Follow" on a decision are what I'd point to in review.

## Task 2: a small bug, then checking the result

The bug: "Avatar is broken for users who signed up with Google."

1. Look. "0 open · 0 assumed", and an excerpt with a bar on the bad line (8.1). The working path beside the broken one taught me something.
2. But is "0 open" *"nothing to decide"* or *"it didn't find anything"*? They look the same (11). I can't tell.
3. Next day, `C`. **Made without you: 1.** "Falls back to initials when the image fails." I'd never have noticed. Best list here.
4. Then Accept or Send back? No hint why it matters or what the repo does elsewhere. I'd accept everything, because Accept makes the row go away.

Walkthrough 8.2 step 3 made me feel small: "You know your Redis setup". I don't.

## What I miss

- **MUST: Explain this.** Select any word, line or cell, one key, plain answer in a side note using our code. Not a row, no 140 limit. (Task 1, step 6)
- **MUST: "Ask someone" as a decision state.** It writes a short question I copy to Slack, and the ticket shows it's waiting. Send still works. (Step 7)
- **MUST: A first run on a sample ticket** that teaches pick, open and ask. (Before step 1)
- SHOULD: Which pattern is current. Last changed and newest use, from git, read by the app. (Step 5)
- SHOULD: A setting to hide Claude's pick until I've opened a cell or chosen. Then show me if we differ. (Step 8)
- SHOULD: Visible buttons for the four or five main actions on the selected cell. Menus are how IntelliJ lost me.
- SHOULD: "0 open" should say what it checked. (Task 2, step 2)
- NICE: Share a table with my senior before I send. (15.2 has it as Next.)

## What I'd cut

- **Flip** (4.3). Six rules to protect my files means I'd be scared of it.
- **`Tab` cycling Row/Option/Decision.** Default to Row; use "+" for the others.
- **Empty `X`.** "Correct it" and "disprove it" should be two labelled actions.
- **Flows** from the MVP (3.5). A scenario row in text would do.

## Monday?

**Only if** it has the three MUSTs. Without them I'd open it for Spread, but I'd be picking diamonds, not learning.
