# Theo, junior engineer, round 3

| Category | Last | New | Why |
| --- | --- | --- | --- |
| Usability | 7.4 | 7.8 | One short key list and `⌘K` (3). |
| Intuitiveness | 7.0 | 7.8 | "Claude · cites" needs no legend (3.2). |
| Performance | 7.4 | 7.4 | Same targets, still unmeasured (10). |
| Functionality | 7.9 | 8.0 | I can explain a word inside a note, and a reply has a clear effect (3.2, 3.6). |
| Security | 7.9 | 8.0 | No more story source for me to approve (3.4). |
| Fun | 7.8 | 8.0 | First run: catch Claude being wrong (3.7). |

Scored before DECISIONS.md. None changed.

## Task 1 (new): "Email customers when a trial ends"

I explain "idempotent", then a word inside that note. No browser. I pick, type my own **Why**, and find Claude disagreed. **Smiled.**

## Task 2: Check on that branch

"Elsewhere: encrypted, 3" tells me what to send back. But who says "Payload is stored in plain text"? (Error 1.)

## Errors and contradictions

1. **Check breaks its own rule.** A bare file and line means "you are looking at the code itself" (3.2). In "Made without you" (7), Claude's sentences end with bare file names. So do the scenario steps (3.5). I'd read them as fact.
2. **New ideas may always look weaker.** Any step with no code makes the whole outcome "no code" (3.5). Does a **new** step count? If so, every unbuilt option loses to today's code, and I'd pick today's.
3. **Repo conventions became "Your choice".** Backoff was "Settled by the repo" in v2. Now the builder is told to choose it (6.1). For me, a convention is an instruction. **This got worse.** The fold in 2.1 also hides the "how we do it here" list I learn from most.
4. **First run never asks a question** (3.7), though asking is one of the two gestures (1).
5. **"Added this year"** (3.3): if that's the calendar year, every pattern reads 0 on 1 January. Say "last 12 months".

## Still missing

- No MUSTs.
- SHOULD: "Follow the repo" as its own group in the ticket.
- Cuts: nothing.

## DECISIONS.md

I accept Q17, Q19 and X1. Q18 is better than what I asked for. Q23 is fair. Q20 is only half done: the plan doesn't promise all three kinds of cell.

## What holds each score back

- Only building can fix: Usability (is it calm with real content?), Performance (real waits), Security (S7), Fun (are the decisions worth picking?).
- Mostly building: Intuitiveness (plus errors 1 and 4), Functionality (plus error 3).

## Another revision, or the first spike?

**The spike.** Fix those five lines first. It's an edit, not a round. What I don't know now is whether Claude finds the decision I'd have missed, and no document can tell me.

## Monday?

**Yes.**
