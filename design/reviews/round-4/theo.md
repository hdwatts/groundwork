# Theo, round 4 (plan v5)

## 1. My day
**9:00.** Inbox has three issues. The first is vague: "Export is confusing for big accounts". **Look** turns it into decisions, costliest first (§2). *Delight.* The button always names my next step (§3.2), which answers "what do I do first?"

**9:20.** Two options, with examples from our repo and a count of recent additions (§3.4). I learn which pattern is dying. Claude's pick stays hidden until I ask or choose. *Delight.* Then I **stall**: For and Against assume I know what an outbox or a poller is. **Explain** exists, but nothing says what it returns.

**9:45.** I think a decision is above my pay grade. **Ask someone** copies it for Slack (§3.6). I switch to Slack, then paste the reply back.

**10:00.** Build (§4.1). I don't know whether "a new test, some services" is a good proof. I press `⌘⏎` twice because the button says to. A trap.

**10:15.** I start a bug and a CSS fix. `⌘J` takes me to the exact row (§3.1). But our repo runs one stack, so whole-app proofs queue. I can't see my place.

**11:30.** The bug is **Stuck**. It shows what failed (§4.4), then expects me to know the fix. I'd sit there, then open VS Code, because the debugger is R2.

**2:00.** Forty-one changes sorted by reason (§7) is a big diff I could follow. *Delight.* **Go to reason** (§8.1) is the feature I'd show friends.

**3:30.** **Land** offers **Open pull request** or **Merge** as equals. I want the safe one chosen for me.

**4:30.** A teammate asks for a review: GitHub, until R2.

## 2. Scores
| Category | Score | Why |
|---|---|---|
| Usability | 7.4 | One next-step key and `⌘J` (§3.1, §3.2). Being stuck has no path for someone who doesn't know the answer (§4.4). |
| Intuitiveness | 6.6 | The four faces are clear. But I must learn core, rack, Look, Must hold, Shape, spread, Settled, sealed, recipe, Recheck, Guarded and four textures. A sample ticket is the only teaching (§3.3). |
| Performance | 7.0 | Real budgets with a build gate (§17), all still targets. The editor and build cloning are unproven (§15.1, §16.3). |
| Functionality | 7.3 | Start to merge in one place. No debugger, PR review or test list at first (§20.1). |
| Security | 7.0 | Very honest (§18.1), and the phone rule is good. I'd run full access without understanding it. |
| Fun | 7.7 | Layers turning solid, go to reason, tests that fail first. |

## 3. The six features
- **Built-in agents: strong.** Steer, answer, rewind, and it reports choices I didn't make (§4.2).
- **Several tickets: strong.** Rack, `⌘J`, overlap warnings (§5.3).
- **Diffs: strong.** Sorted by why, every change counted (§7).
- **Proof upfront: strong.** Fails first, then sealed, and run by the app (§6).
- **Phone: adequate.** Safe and simple. Needs Tailscale.
- **Memory: adequate.** Small, editable, self-cleaning. But it learns *my* habits, which may be wrong.

## 4. First release
Enough for normal tickets, not lost days. Too much for one or two people.
- **Earlier:** **Look** and the option table, a thin version in step 2. They are the reason to choose this.
- **Earlier:** plain breakpoints for TypeScript, before **Watch**.
- **Later:** automatic learning. Ship typed rules first.

## 5. Missing, and errors
- **MUST: help when stuck.** On **Stuck**, show the likely cause, what to check first, and **Ask someone** with the failure attached.
- **MUST: Explain, specified.** Plain words, for this repo, on any term, proof, code line or diff change, not only cells.
- **SHOULD:** say on each proof what it would *not* catch.
- **SHOULD:** a per-repo default of **Open pull request**.
- **SHOULD:** names on textures at first use, and a key.
- **SHOULD:** my place in the stack queue.
- **NICE:** "What I learned".

**Errors**
1. Principle 3 says agents work in their own copy, and a fence bars their file tools from my checkout (§4.3). §5.1 offers **In your checkout**.
2. The §3.1 drawing shows Retry as **Stuck** in the rack and **Building** in its header.
3. S5 needs ten copies of this app in step 0, but the app first runs in step 1.
4. "Only the app can mark something proven" (§1.1), yet **Your word** is a proof (§6.1). They look equally solid.
5. "No other panels" (§3.2), but Inbox, Memory, Recipe and Activity exist, and Memory has no stated way in.
6. Six ticket colours cannot identify every ticket in a file's margin (§8.1, §13).
7. Nothing says whether **Land** works when a proof failed.

**Cut:** **Disprove** and **Correct** as separate actions (put them under **Explain**) and **On top of it**.

## 6. Plan or product?
- **Plan can raise:** Usability and Intuitiveness (stuck help, Explain, fewer words), Functionality (debugger order), Security (explain full access at first build).
- **Only a product can raise:** Performance and most of Fun.

## 7. The look
Mostly yes. Chalk paper, ruled tables and no cards sound calm. Worries: salmon and brick rose sit close to survey pink, which must mean only "needs you". Four textures in a tiny core may blur, so keep the words.

## Monday
**Only if** Stuck and Explain help someone who doesn't know the answer, and I can keep VS Code for debugging until R2.
