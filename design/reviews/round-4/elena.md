# Elena, round 4 (plan v5)

Full access is the user's choice and I accept it. I don't accept the app claiming more than full access allows.

## 1. A day, three tickets

- **8:45.** An auth fix, a webhook change and a customer's bug are in the rack. The Build screen names permissions, place and proofs (4.1). Delight.
- **9:30.** The customer bug was filed in Linear by a teammate, so "outside your team" (18.1) doesn't match and Guarded isn't suggested. **Stall.**
- **10:00.** I turn Guarded on. The agent edits a test helper, then the app runs the proof. Nothing says that run is sandboxed. **Stall.**
- **11:00.** `⌘J`: a prompt with the exact command. Delight. **Always** goes to "your own settings" (4.3). This repo, or everywhere?
- **13:00, phone.** One pick, Face ID, no permission prompts.
- **15:00.** Diff by decision, **Tests weakened** first. Delight.
- **16:00.** I leave for GitHub to review and my old IDE to debug (20.2).

## 2. Scores

| | | |
| --- | --- | --- |
| Usability | 7.5 | `⌘J` and one reason per ticket (3.1) |
| Intuitiveness | 7.1 | Clear faces; four textures plus ticket colours to learn (13) |
| Performance | 6.8 | Honest budgets, nothing measured (17) |
| Functionality | 7.5 | Whole ticket covered; review and debugger wait (20.2) |
| Security | 5.8 | 18.1 is unusually honest, but sections 1.1, 4.3, 10.2 and 15.3 promise more than a shell permits |
| Fun | 7.8 | Cores turning solid (13) |

## 3. Required features

- **Built-in agents: strong.** Real sessions, my own rules (4, 15.2).
- **Several tickets: strong.** Overlaps, turns, Catch up (5).
- **Diffs: strong.** Suspicious first, every change counted (7).
- **Proof upfront: adequate.** The evidence sits where the agent can write.
- **Phone: adequate.** Right rule; reading, "answer" and the local port are unspecified.
- **Memory: adequate.** Visible and small, but two sightings activate a rule unasked.

## 4. First release

Enough to work in; too much to build for one or two people.

- **Earlier:** Guarded, trust and protected state appear in no step. Put them in step 2, before the monorepo and its `.env.local` join. So do S6 and S7. S9 must gate step 6.
- **Later:** automatic rules. Typed rules and suggestions first.
- **Out of the first release:** phone **Tell**.

## 5. Missing

**MUST**

1. **Protect the app's own record.** The fences stop *file tools* (4.3). A shell can rewrite ticket JSON: proof results, sealed hashes, `approvedAt`, `mayTell`, a new `Device` passkey, a memory rule (15.5). Then "only the app can mark something proven" is false. Keep devices, approvals, seals and results under a key other programs can't use silently; show **Changed outside the app** on mismatch. Test shell attacks in S3 and S6.
2. **Guarded must cover what the app runs.** Proofs, recipe scripts, the running app and language servers execute code the agent wrote. Claude Code's sandbox covers only its own Bash. An approved `bin/setup` can have new contents. Run them in an equivalent sandbox; otherwise Guarded is bypassed by design.
3. **Finish the phone's design.** Require a paired session for reading and Stop, not just a signature for actions. Check host and origin, and trust no identity header on the local port: agents and web pages on the Mac can reach it. Free-text "answer" to a builder is **Tell**; put it behind the same switch.
4. **Keep the release key away from building agents.** Full-access agents build Groundwork (16), which then updates colleagues automatically (18.3). Sign elsewhere, after a second person approves.

**SHOULD**

- List changes that make code run (`.claude/`, hooks, package scripts, CI, recipe) at the top of the diff.
- Trust the branch, not only the repo. A reviewed branch **[R2]** can bring hooks and MCP servers.
- Suggest Guarded for pasted text and outside comments mid-build.
- Show the scope of **Always**.
- Keep secrets out of Activity and snapshots.
- Block plain `git push` when **Agents may push** is off; today it is only an instruction (4.3).

**NICE:** export a ticket's Activity.

## Errors

- **10.2:** "at worst a wrong pick". A pick becomes an instruction to a full-access builder, possibly worded by hostile text. Also "everything else is a choice from a list" contradicts "answer, ask".
- **10.1:** Tailscale Serve reaches the tailnet, subject to its access rules, not "your devices only". That can include colleagues.
- **1.2, 18.1:** "Your checkout stays yours" and code "can always be put back". Worktrees share `.git`; a shell can alter its hooks, config and the hidden commits.
- **15.2:** `--strict-mcp-config` can still load `claude-artifacts` (facts file). Looking sessions need `CLAUDE_CODE_DISABLE_ARTIFACT=1`, or "cannot act" is unproven.
- **15.2:** the plan doesn't say what happens to our fences if the user's settings disable all hooks. Check, and refuse to start.
- **11:** rules learn from "a test that caught something", but the wording session never sees tests.

**Cut:** phone Tell, automatic rule activation, production monitoring (9).

## 6. Plan or product?

The four MUSTs could raise **Security** to about 7.5; scheduling review earlier would lift **Functionality** slightly. The other four need a product.

## 7. Eight hours of it?

Yes. One reserved pink makes an alert mean something. Brick rose and salmon sit too near the diff's ochre red.

## Monday

**Only if:** the four MUSTs are in, S7 passes and Anthropic says yes. Until then, only on its own repo.
