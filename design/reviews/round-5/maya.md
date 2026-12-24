# Maya, round 5 (plan v6)

## Scores
- **Usability 7.7** (was 7.1). Type, talk or ticket (2) covers my whole morning, and `⌘O` is an honest way out.
- **Intuitiveness 7.3** (7.0). Everything now has a place (3.2). The textures still need learning.
- **Performance 7.0** (6.6). The stack switch is budgeted, and catching up no longer uses the one stack (5.3, 17). Landings still queue.
- **Functionality 7.4** (6.7). Model, effort, skills and plain sessions are in. Reviews and the debugger still send me elsewhere.
- **Security 7.5** (6.8). Signed journal, proofs inside Guarded, and shell bypass admitted (18.1).
- **Fun 7.9** (7.6). Holding a key to flip two live variants (3.5).

## Six features
Built-in agents strong. Several tickets strong. Diffs strong. Proof strong. Phone adequate: safe, but late and minimal. Memory adequate: typed rules first, benefit unproven.

## MUSTs
All three met on paper: **Talk**, model and commands, **Bring in session**. Commands remain **[A]** until S3. No new MUST.

Still SHOULD: subagents, background tasks and context use shown in Activity.

## Errors
1. **3.3, 5.1, 20.3:** a session brought in from my terminal has uncommitted work in my checkout, where agents may not work. Fix: say that its changes are copied to a new worktree and the checkout is left alone.
2. **12, 3.1:** any later edit makes a proof stale, so "Arrives twice" cannot stay solid while another row is being built. Fix: show "passed, being rechecked".
3. **12, 5.4:** landing merges main, which stales my "Look at it" yes. Fix: keep the yes unless the new picture differs.
4. **6.3:** proofs run whenever the agent ends its turn, so a question could take the whole app. Fix: run quick proofs per turn, whole-app ones only when it says it is finished.
5. **18.1, S6:** S6 requires that no shell attack forges the record in step 2, but 18.1 says an impostor is possible until step 4. Fix: exclude that case from S6, or sign off the Mac earlier.
6. **S7, S4:** S7 must pass before the monorepo's secrets are copied, but S4 runs its recipe in step 0. Fix: use dummy secrets in S4.
7. **3.5:** typing mirrored to both variants is **[A]** with no spike. S1 only flips pages. Fix: add it to S1.

Nothing important got worse.

## Phone and learning memory in the second release
Right call: both need solid tickets and proofs first, but the user listed them as required, so they should agree to the wait explicitly.

## Another revision or step 0?
No. Fix the seven lines above and start step 0.

## Monday
**Only if** S3 passes.
