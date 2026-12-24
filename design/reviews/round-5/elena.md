# Elena, round 5 (plan v6)

**1. Scores.** Usability 7.8 · Intuitiveness 7.4 · Performance 7.0 · Functionality 7.6 · Security 7.1 · Fun 8.0

Security was 5.8: 18.1 is now honest about shells, Guarded covers proofs, and the phone lost its dangerous verbs.

**2. Features.** Built-in agents strong. Several tickets strong. Diffs strong. Proof strong. Phone adequate: sound design, not in the first release. Memory adequate.

**3. Earlier MUSTs.** Guarded, the phone and the release key: met on paper. The protected record: partly.

**Remaining MUST: finish the journal's design before step 2.**

## The signed journal

**Holds:** edits, forgery without the key, and an older copy are detectable.

| Gap | Fix |
| --- | --- |
| **Key access.** Naming Keychain entries per profile (15.4) is not access control. An access group admits any app signed for it. If agent-written development builds share it, no impostor is needed. | A release-only access group. Development builds use another signing identity. New key at step 4. |
| **Who can call it.** Hooks and tools reach the app by socket. So can any shell. | Only the app's own interface or a verified phone pick may create a pick, yes, approval or device. |
| **App as target.** A debugger or injected library would use the key. | Hardened runtime, no debug entitlement. Never request Accessibility: agents the app starts may inherit it and press its buttons. |
| **Coverage.** `guarded`, `mode`, **Always in this repo**, **Agents may push** and repo trust are not listed as signed. A shell could turn Guarded off. | Sign them all. The journal is the authority; ticket JSON is only a copy. |
| **Replay.** What an entry covers is unstated. | Bind profile, ticket, version, sequence number, previous entry, and the hash of what was approved. Runs add tree, command and seals. |
| **Rollback.** A crash between writing the entry and updating the Keychain looks like tampering. So does a restored backup. | Accept one validly signed entry ahead. After a restore, ask again and rerun proofs. |
| **What was run.** Ignored files are outside the tree. A patched `node_modules` test runner passes, and is signed honestly. A leftover process can swap a file mid-run. | Stop the agent's processes, check seals before and after, and reinstall dependencies before landing. |

**A full-access shell can still** void everything by damaging the file, fool a test runner, read all of it, and act outside the app.

**Wording for 18.1:** "Changes to an entry are detected when the app next reads it. **Proven** means this app recorded this result for these tracked files. It does not mean that the test or its tools were honest." Replace "only to apps signed by us" with "only to apps signed with our release entitlement".

## 4. Errors

- **20.1:** the journal is in no step. Add it to step 2, before S6.
- **11, 15.5:** you may edit the memory file, but kept rules are signed. Return outside edits as **Suggested**.
- **10.3:** only a pick needs Face ID. A yes to a picture makes a layer solid, so require it there too.
- **9.1, 1.2:** anyone, or any agent, can write a ticket file saying Dana decided. Show **from file**, with the commit's author.
- **18.1, Guarded:** "writes only in the worktree" breaks commits, because `.git` is shared. Allow objects and its own branch, never hooks or config.
- **18.1, Guarded:** "everything the app starts" excludes Docker, where this team's Ruby tests run. Say so.
- **18.1, Guarded:** reads are unlimited and a listed host can receive data. Block credential folders.

**5.** Right call: a phone that approves things needs a trustworthy record first. But the user called all six required, so ask them.

**6.** No. Apply these fixes in place and start step 0.

**Monday:** only if the journal gaps are closed, S6 and S7 pass, and Anthropic says yes.

*Keychain and permission-inheritance points are from my own knowledge; Apple's cited page returned only its title. Test both in S6.*
