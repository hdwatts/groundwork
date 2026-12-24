# Elena: round 1

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 7.2 | One table, one Send screen (§3.2, §6.1), but many marks to learn |
| Intuitiveness | 7.0 | Ask a row, pick a column (§1) is clear; the trust prompt (§12) is not |
| Performance | 7.3 | Budgets with a build gate (§10); all still targets |
| Functionality | 6.2 | Check (§7) is excellent; nothing for a 300-person rollout |
| Security | 5.0 | Good read-only instinct (§9.3), but §12 claims controls it doesn't enforce; no audit or update story |
| Fun | 6.8 | "Made without you" (§7) is a joy |

## Two tasks

**1. "Rotate webhook signing keys without downtime", from a pasted vendor advisory.** Look asks **Trust acme/billing?** (§12). It mentions neither the repo's `.claude/settings.json` nor my source going to Anthropic. I stall. Then I smile: "both keys valid at once" becomes a Must hold (§3.5). I press `E` to paste log output for a cell (§3.2). It contains a live token. Nothing warns me, and it is now in plain JSON, a Claude session and possibly the ticket.

At Send, sketches and long tickets move to `.git/groundwork/` and the prompt only points there (§6.2). I approved a pointer; I never saw the sketch's HTML source.

**2. Checking a colleague's build, then flipping a prototype.** `C` tells me "Payload is stored in plain text" (§7). I smile. Then `F` shows a file list, not the code, and one click later my dev server runs it (§4.3).

## Threat model

**What runs without approval?** After one trust click, every Look reads the repo and sends code to Anthropic. After one flip click, generated code runs on my laptop.

**Hostile content to harm**

1. **Repo comment or pasted issue → cell → ticket → building agent.** The main path: a harmless agent writes for one with a shell. §6.1 says the ticket is "not written by a model", but option names and reasons are. A poisoned "Why" arrives under DECIDED, with my authority. §12 names only repo text as hostile; pasted issues and images are too.
2. **Sketch HTML → building agent.** Comments and hidden elements are invisible in the picture and readable in the file. That breaks "you see the exact text first" (§12). So does Send from the panel (§3.1).
3. **Prototype → Flip → execution.** Rule 5 is a blocklist, so it fails open. Not listed: `vite.config.ts`, `Makefile`, git-hook folders, `CLAUDE.md`, `.mcp.json`. The last two can steer my next Claude session. Nothing says a changed prototype asks again.
4. **Repo settings → the `claude` process.** Hooks and MCP servers are handled (§9.3). Project environment variables, credential helpers and allow rules are not mentioned. Trust is asked once; a `git pull` can change them.

**Claimed versus enforced**

| Claim | Reality in the plan |
| --- | --- |
| "Every path in a tool call is … refused outside the repo" (§12) | True only of Groundwork's own tools. Built-in `Read`, `Grep` and `Glob` bypass the app. Containment rests on Claude Code's rules; S3 doesn't test it. |
| "Read-only by construction" (§9.3) | By configuration, as §12 admits. The startup check is **[A]**. |
| Secret files denied | A filename list for `Read`. Nothing shows `Grep` obeys it. |
| Sketches: no network, "no bridge to the app" | No test. `⌥`-click selection (§3.4) needs some channel out of the page. |
| No telemetry, no app network | Welcome. Publish an egress test. |

**At rest.** Tickets hold "dirty file copies" (§9.4), excerpts, pastes and a log of Claude's output, with no encryption or retention limit stated.

**Supply chain.** Signing, notarization, updates and dependencies are absent. How does a security fix reach 300 laptops? `claude` is resolved through a login shell and launched with a captured environment (§9.3), so it may inherit cloud keys.

## Missing

- **MUST: Enforced read boundary.** Use the app's own path-checked, secret-filtered read and search, as prototypes do for `read_file`. Moment: first hostile repo.
- **MUST, if Flip stays: allowlist and diff,** asking again when content changes. Moment: task 2.
- **MUST: Full handoff preview.** Every attached file, including sketch source, with model-written lines marked. Moment: task 1.
- **MUST: Local audit log.** Files read, text sent, flips, trust grants; exportable to our SIEM. Moment: the first incident.
- **MUST: Signed, notarized builds,** a stated update route, SBOM and a disclosure contact. Moment: the approval form.
- **MUST: Managed policy by MDM.** Allowed repos, denied paths, Flip, retention. Moment: rollout.
- **SHOULD: Adversarial spike S7.** Poisoned repo, issue, image and sketch, rerun on each `claude` version. Moment: every upgrade.
- **SHOULD: Secret scan** on paste, storage and Send. Moment: my pasted token.
- **SHOULD: Trust prompt that lists repo settings** and asks again when they change. Moment: after `git pull`.
- **SHOULD: Retention limit** and minimal `claude` environment. Moment: a lost laptop.

## Cut

- **Flip.** Most risk, fewest tickets (§15.1).
- **Prototype patches in the ticket** (§6.1 toggle). Unreviewed code.
- **`.git/groundwork/`.** It hides agent instructions where nobody looks. Use a visible ignored folder.

## Monday?

**No** for 300 engineers; §12 itself blocks distribution until Anthropic confirms the terms. **Only if** for a pilot: five people, non-sensitive repos, Flip removed, read boundary enforced and tested.
