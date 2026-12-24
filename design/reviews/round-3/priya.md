# Priya, principal engineer: round 3

Scored before DECISIONS.md.

| Category | Last | New | Reason | Holding it back |
| --- | --- | --- | --- | --- |
| Usability | 7.9 | 8.2 | Few keys (§3); repos carried through Send and Check (§6.2, §7) | Building |
| Intuitiveness | 7.9 | 8.0 | "Who is speaking" beats symbols (§3.2), but errors 2 and 3 blur it | Plan, then building |
| Performance | 7.7 | 7.7 | Nothing proven yet (§10); recheck load is unbounded (§5.4) | S2, S4 |
| Functionality | 7.8 | 8.0 | My reason is mine (§6.1); committable record is weaker (§3.6) | S2 |
| Security | 8.1 | 8.3 | No terminal exit (§12.1); one policy for every tool (§9.3) | S3, S7 |
| Fun | 7.8 | 7.9 | Disproving Claude in the first run (§3.7) | S2 |

## Two tasks

**Split a shared table across two services (new).** I pick, and Send prints my reason as mine. I stall at the failure scenario (error 1).

**Event contract, a month later.** Checkout age shows, "1 new match" claims no more than it knows, and Check takes a branch per repo. Round 2's MUST is met.

## Errors, worst first

1. **The weakest-step rule makes most outcomes "no code"** (§3.5). My request, and it needs correcting. "Worker dies" is my premise, not Claude's claim, so it never has code. Steps marked **new** have none either. Nearly every failure scenario then gets the same label. §3.2 still shows "Arrives twice" citing code. Fix: label the premise **given**, label new steps **proposed**, and apply the rule to the rest.
2. **Claude's sentences appear without Claude's name.** By §3.2, a bare file and line means code itself. In Check, "Payload is stored in plain text · create_webhook_outbox.rb:9" (§7) is a conclusion. So are the steps in §3.5. This breaks principle 3.
3. **"Left to Claude" hides three things again** (§2.1): I passed, it overflowed, or the repo settles it. Worse, the ticket lists a settled convention under YOUR CHOICE as "Suggested" (§6.1). v2 was better. Print settled items as "Follow the repo".
4. **Recheck is vague** (§5.4). "Live" is undefined. If it excludes Done, old decisions rot unseen. Rechecking after every branch switch, for every live ticket adds up. Feature branches will raise false Rechecks.

**Made worse:** no Markdown record (X4). HTML is poor in a pull request. SHOULD: add one to the Export folder.

## MUSTs and cuts

None.

## Another revision, or the first spike?

**Build the spike.** Errors 1 to 4 are an hour of wording and need no fourth review. Whether Claude finds the decisions that matter (S2), and whether cited code supports its claims (S4), decide if I use this. Put a contract change across repos in S2's twenty tickets.

## Monday?

**Yes**, once S2 and S4 pass, for design work and RFC review. I would now commit an Export.
