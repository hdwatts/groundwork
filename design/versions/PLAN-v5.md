# Groundwork: product and engineering plan, v5

*A working name, without a trademark search. It avoids "Claude Code", as Anthropic's terms require.*

**[A]** marks an assumption we have not verified. **[T]** marks a target we chose. Bracketed numbers refer to section 22. Names, code and figures in the examples are invented. **[R2]** and **[R3]** mark what arrives in the second and third release (section 20). Everything unmarked is in the first.

---

## 1. The thesis

Editors were built around files, because typing code was the work. Now agents type most of it. They make decisions you never see, say "done", and leave you to find out whether either was right.

**Groundwork is an IDE built around the ticket. A ticket is a list of decisions, and each one is carried all the way through: you decide it, an agent builds it, the app proves it, and what you taught it on the way is remembered.** The rest of an engineer's day happens around that line: reading and editing code, a terminal, running and debugging, reviewing, merging.

| Decision | Decided | Built | Proven |
| --- | --- | --- | --- |
| Arrives twice | Delivered once | 2 files | Test passed, 14:02 |

Open **Decided** to compare options. Open **Built** to see the changes made for that decision, and only those. Open **Proven** to see what was run and what it said. And from any line of code, go back the other way, to the decision that put it there.

### 1.1 What makes it different

- **From an editor with an agent in a side panel:** the work is organised by what you decided, not by files or by what was said.
- **From apps that run many agents:** they show sessions. This shows what is settled, proven, and in need of you.
- **From an agent's own "done":** only the app can mark something proven.

### 1.2 Principles

1. **Every statement says who made it:** a file, Claude, a test run, you, or a colleague.
2. **Nothing is done because an agent says so.**
3. **Agents work in their own copy.** Your checkout stays yours until you land a ticket.
4. **Changes to code can be undone**, one at a time or all at once.
5. **You can always go on.** An open decision or a missing proof never blocks a build. It is shown as what it is.
6. **Having to leave for ordinary work is a gap.** Section 20.2 lists the ones that remain.

---

## 2. Effort in proportion

The number of decisions sets the ceremony. A one-line fix is a ticket with none, or no ticket at all: open the file, change it, commit.

Claude proposes a decision only if at least two options are reasonable **in this repo**, someone would notice the difference, and nothing already settles it.

| A decision is | Meaning |
| --- | --- |
| **Open** | Yours to make. At most seven, costliest to reverse first. If you asked someone, their name is on it. |
| **Decided** | You picked. |
| **Settled** | A repo convention, `CLAUDE.md` or your own memory answers it. The source is attached. |
| **Left to Claude** | You passed, or it fell below the limit. The builder chooses and reports. |

A decision can depend on others and opens once they are made. Changing one marks its children **Recheck**.

**Must hold** is the other kind of line: something that has to be true at the end, such as "Arrives twice: delivered once". It always has a place for a proof.

---

## 3. The window

### 3.1 The rack: several tickets at a glance

Before anything is built on a piece of ground, engineers drill out a **core**: a column of earth that shows, layer by layer, what is solid. Every ticket is drawn as one.

```
┌ billing ───────────┬──────────────────────────────────────────────────────────────────┐
│ Needs you 2        │ Retry failed webhook deliveries                                   │
│ ▐█▓▓░┄▌ Retry      │ Building · 9 files · 212k tokens                 Stop · Land · ···│
│         webhooks   ├──────────────────┬────────────────────┬─────────┬────────────────┤
│         Stuck      │                  │ Decided            │ Built   │ Proven         │
│ ▐░░┄┄ ▌ Archive    ├──────────────────┼────────────────────┼─────────┼────────────────┤
│         invoices   │ █ Arrives twice  │ Delivered once     │ 2 files │ Test passed    │
│         2 open     │                  │                    │         │ 14:02          │
│ Working 1          │ ▓ Where retries  │ Outbox table       │ 3 files │ –              │
│ ▐████▓▌ Tax event  │   live           │                    │         │                │
│         Proving    │ ▓ One record     │ An attempt         │ 2 files │ –              │
│ Waiting 1          │ ░ Give up after  │ 24 hours           │ Now     │ Test, fails    │
│ ▐░░░  ▌ Dunning    │                  │                    │         │ as it should   │
│         after Retry│ ┄ Who sees       │ Priti · 4 days     │         │                │
│                    │   failures       │                    │         │                │
│ ▐ ··· ▌ Your       ├──────────────────┴────────────────────┴─────────┴────────────────┤
│         checkout   │ Made without you 1 · Settled 3 · Left to Claude 1                 │
│                    ├──────────────────────────────────────────────────────────────────┤
│ + New    Inbox 6   │ Ticket   Code   Changes 41   Run                  Tell the agent / │
└────────────────────┴──────────────────────────────────────────────────────────────────┘
```

Each layer of a core is one line of the ticket, and its texture says how solid it is: **open** is an empty outline, **decided** is loose, **built** is packed, **proven** is solid. A failed proof is a crack across the layer. In the ticket itself the same core runs down the left edge at full size, so the rack is a small picture of the page.

The rack is sorted into **Needs you**, **Working**, **Waiting** and **Ready**. Each ticket shows one reason: **2 open**, **Allow?**, **Test failed**, **Stuck**, **Conflicts 1**.

**`⌘J` jumps to the next thing that needs you**, in any ticket, and puts you on the exact row or question. Answer it, press `⌘J` again. This is how one person handles five tickets. Nothing takes the focus while you type or read.

### 3.2 Four faces

Everything in the rack has the same four faces, and there are no other panels:

| Face | Holds |
| --- | --- |
| **Ticket** `⌘1` | Decisions, and what became of each |
| **Code** `⌘2` | The editor, opened on this ticket's files |
| **Changes** `⌘3` | The diff, and landing |
| **Run** `⌘4` | The app, its logs, terminals, and the debugger **[R2]** |

`⌥`-click a face, or a ticket, to put it beside the current one. Each ticket comes back exactly as you left it, with one line on what happened since.

**Your checkout** is always in the rack, for work that has no ticket: reading, a quick edit, a git command. Its loose changes can be committed as they are or made into a ticket.

| Key | Action |
| --- | --- |
| `⌘⏎` | The next step, named on the button: **Look**, **Build**, **Land** |
| `⌘J` | Next thing that needs you |
| `⌘P` | Find anything: files, names, text, decisions, or a question |
| `⌘K` | Every other action: type a few letters |
| `⌘.`, `⌘Z` | Stop, undo |
| `/`, `Space`, arrows, `1` to `4`, `0` | Outside a text field: tell or ask, open, move, pick, leave it to Claude |

One setting replaces the unmodified keys, except arrows and `Space`, with modified ones. Shortcuts can be changed, with IntelliJ and VS Code sets for the editor.

### 3.3 Starting a ticket

**Inbox** lists issues assigned to you in Linear and GitHub, and pull requests waiting for your review. Opening an issue makes it a ticket. When it lands, the issue is updated.

Or press the global hotkey and type, paste or drop an image. **Look** finds decisions. **Build** goes straight to building. `+` adds more repos to read. From a Claude Code session in any terminal, "open those two in Groundwork" makes a ticket with the options as columns.

First run opens a finished sample ticket, then **Choose a repo**.

### 3.4 Deciding

Opening a decision shows its options as columns and questions as rows.

```
│ Where do retries live? │ 1  Job retries            │ 2  Outbox table         + │
├────────────────────────┼───────────────────────────┼───────────────────────────┤
│ In billing             │  retry_on Timeout,        │  scope :due, -> {         │
│                        │ email_job.rb:12        +2 │ ledger_outbox.rb:8     +1 │
│ For                    │ Nothing to build.         │ Attempts can be queried.  │
│                        │ Claude · cites            │ Claude · cites            │
│                        │   email_job.rb:12         │   ledger_outbox.rb:8      │
│ Against                │ Lost if Redis restarts.   │ A table and a poller.     │
│                        │ Claude · no code          │ Claude · proposed         │
│ Touches                │ 1 file                    │ 4 files, 1 new table      │
│                        │ Claude · cites deliver.rb │ Claude · proposed         │
```

- **The last line of a cell says who is speaking.** A file and line alone is the code itself. **Claude · cites** points to code the app has found. **Claude · proposed** does not exist yet. **Claude · no code** has nothing behind it. A name is a person.
- **Rows that are always there:** your repo's own examples, **For**, **Against**, **Touches**. Stored data and contracts add **Shape**, **Old and new together** and **Rolling back**. A bug's options are its possible causes, with **What the logs would show**.
- **Ask** adds a row, answered for every option. `+` adds an option, from text or a picture.
- **Claude's pick stays hidden** until you ask for it or pick. After you pick, **Why** takes your reason, or stays empty.
- On any cell: **Explain**, **Correct**, **Disprove** (a fresh session tries to refute it), or **Write** your own.

`Space` on a code cell opens **the spread**: every example of each pattern, side by side, cut to the enclosing function, with the pattern's lines marked and a count of how many were added in the last 12 months. That hints at which pattern is on its way out.

**Shape** shows the schema, payload or interface each option would create, side by side, up to 40 lines, with differing lines marked. You can edit it.

**A row can be a scenario.** "The worker dies halfway" is answered as steps for each option. What you typed is **given**, steps that do not exist yet are **proposed**, and steps about today's code must cite it or the outcome reads **no code**.

### 3.5 Try both [R2]

**Try both** builds each option for real, in its own worktree, with its own agent. The button shows the usual cost: **~180k tokens each**.

- **What the code does.** The diff view (section 7) puts the two side by side, one row per job: "Decides whether to try again: 1 file against 3". The core difference comes first. Identical changes are folded, and boilerplate is labelled as Claude's word.
- **How it looks and feels.** The running options fill the window, and `←` `→` flip between them at the same address and scroll position. Where only one copy can run, you flip between recordings of each state. **What differs** lists measured differences, such as "Row 48 → 36 px".
- **For a visual decision** the rows are states: empty, typical, many, failed, narrow, keyboard only. 

Picking one offers **Build from this**. The other is discarded.

### 3.6 Other people

**Ask someone** copies a question with its options, ready for Slack. The decision shows the name and age. You paste the reply in under that name, and still pick. **Copy ticket** gives it all as Markdown.

---

## 4. Building, here

### 4.1 What you see

`⌘⏎` on **Build** shows one screen first: the ticket as the agent will get it, where it will work (section 5), what will prove it (section 6), and which permissions it has. `⌘⏎` again starts.

While it works, the ticket fills in. The row being worked on reads **Now**. Changes appear under the decision they serve. One line at the top says what the agent is doing. **Activity** holds the full transcript.

### 4.2 Talking to it

| You want to | You do | What happens |
| --- | --- | --- |
| Steer | `/` and type, or comment on a changed line | It arrives when the current tool call ends |
| Interrupt | `⌘.` | The turn ends. **Resume** or **Tell**. |
| Answer | Pick, as with any decision | The agent goes on |
| Undo | **Rewind** to any point in Activity | The worktree returns to that point. The agent is told. |
| Fix three lines yourself | `⌘2` and type | Your edits show as yours. The agent is told. |

**The agent must report a choice the ticket does not cover.** If it is cheap to reverse, it picks one and the line appears at once under **Made without you**, with **Accept** or **Change**. If it is costly, it becomes an open decision, and the agent works on something else or waits. It stops before anything you asked a person about.

### 4.3 Permissions are yours

A building agent runs with **your Claude Code set-up, unchanged**: permission mode, rules, hooks, skills, MCP servers. The Build screen names it, for example **Full access**. Groundwork does not add a stricter regime of its own.

It adds four fences, to keep tickets apart and proofs honest: an agent's file tools cannot edit your checkout, another ticket's worktree, a sealed test (section 6.4), or Groundwork's own data. Agents are also told not to push, because landing is yours. **Agents may push** is a switch.

**When a prompt does come**, it is a need like any other: the exact command, why it was not covered, and **Allow once**, **Always** or **No**. **Always** is written to your own Claude Code settings, where you would expect it. A prompt waits as long as you do. If the wait ends for technical reasons the answer is no, and allowing it later grants that exact command once.

With full access there are few prompts. Section 18.1 says what protects you then.

### 4.4 When it stops

The builder stops when the proofs pass, when it needs you, or when it is stuck: three rounds without a new proof passing **[T]**. **Stuck** shows what failed and what it tried. When everything holds, the ticket reads **Ready**. You read the diff and press **Land**.

---

## 5. Several tickets at once

### 5.1 A worktree per ticket

Each building ticket gets a git worktree: a second working folder on its own branch, sharing the repo's history. A ticket's diff is its branch. Its proof tests that ticket and nothing else. Undoing it means deleting a folder.

For a small change, the Build screen also offers **In your checkout**, one ticket at a time.

### 5.2 The recipe

A fresh worktree lacks dependencies, secret files, ports and a database. One **recipe** per repo supplies them, and says what the machine can hold:

```
┌─ Recipe ───────────────────────────────────────────── billing · last run 14 s ┐
│ Copy            .env.local                           from .worktreeinclude      │
│ Clone           node_modules, vendor/bundle                                     │
│ Set up          bin/setup --skip-server                                         │
│ Services        Tests need  postgres, redis              one set per ticket     │
│ Whole app       bin/dev                                  running at once  1     │
│ Pull request    preview environment, label "preview"                            │
│                                                                    Test · Edit  │
└─────────────────────────────────────────────────────────────────────────────────┘
```

- Claude drafts it. You approve it once, and again if a command changes. **Test** builds a worktree and runs one proof. It can be committed, so the team shares it.
- **Clone** uses the Mac's copy-on-write files, so dependencies take almost no time or disk until they change **[A]**.
- **Running at once** is the repo's own limit. A small app might allow ten, a large local stack only one. Tickets then take turns.

Worktrees live in one folder outside the repo. They are deleted when a ticket is merged or discarded. 

### 5.3 Overlaps and conflicts

Isolation moves the clash to merging, so Groundwork looks for it early.

- **Before a build**, the **Touches** rows of active tickets are compared. **Overlaps Retry webhooks · deliver.rb** offers **Build now**, **After it** or **On top of it**, which starts from the other branch.
- **During a build**, git trial-merges each branch with main and the others, touching no files. A real conflict shows as **Conflicts 1**.
- **After one lands**, the others offer **Catch up**: their agent merges the new main and the proofs run again.

A conflict shows both sides with the decision behind each. You pick, edit, or let the agent merge them. Three agents build at once by default **[T]**. Others wait in rack order.

### 5.4 Landing

**Land** merges the latest main into the worktree and runs the proofs once more, so **Ready** means ready against today's main. Then choose **Open pull request** or **Merge**. The commit message lists the decisions and your reasons, so they reach colleagues without Groundwork.

With a pull request, the ticket stays in the rack. **CI is one more proof**: a failure brings the ticket back to **Needs you**, with the log and **Fix**. Review comments arrive as rows under their author's name.

---

## 6. Proof

### 6.1 Chosen before the build

Every Must hold has a proof, and any decision can. Claude suggests them during the Look, from the commands your repo already uses. You see and edit them before you press Build.

| Proof | Passes when |
| --- | --- |
| **New test** | It fails before the build and passes after |
| **Command** | It passes. It is also run before the build, so an old failure is not blamed on the ticket. |
| **Look at it** | The app shows the result and keeps a picture. You say yes. |
| **Your word** | You say yes |

A line without one reads **No proof**. It never reads as proven.

### 6.2 Where it runs: the cheapest place that proves the point

| Place | Good for | Cost |
| --- | --- | --- |
| **Worktree** | Logic, types, components in isolation | Seconds, any number at once |
| **Some services** | Database and queue behaviour | A few containers per ticket |
| **Whole app** | A flow through everything | Takes turns if only one fits |
| **Pull request's environment** | The same, without your Mac | Minutes, and a pushed branch |

Claude proposes the cheapest place and says why if it goes higher. "Arrives twice" needs a database, not the whole app. Each result shows where it ran. If whole-app proofs would queue for long, **Prove in pull request** opens a draft, waits for the environment, and runs them there.

### 6.3 Who runs it, and when

**The app runs proofs, not the agent**, using the commands shown on the Build screen. They run before the build, when the agent says it is finished, and before landing. **When the agent tries to finish, the app holds it, runs the proofs, and sends back whatever failed.** The agent cannot end the ticket. It can only be let go.

### 6.4 Weak and gamed checks

- **A separate session writes the new tests**, from the Must hold and the Shape, before the builder starts. 
- **The test has to fail first**, on its assertion, not because something is missing. The test writer may add empty stubs.
- **Then it is sealed.** The builder's file tools cannot edit it. The app also compares it before every proof. If the agent thinks a test is wrong, it asks, and you see the change.
- **Existing tests are watched.** A removed assertion, a skipped test or an updated snapshot goes to the top of the diff as **Tests weakened 1**.
- **A fresh session reads the result** against your decisions and looks for special-casing. It says **Kept**, **Broken** or **Unclear** and must cite changed code. That is Claude's word and is labelled so. It never makes a layer solid.

A test can be honest and still too weak. You see every test before you land.

---

## 7. Diffs

A diff sorted by file name tells you where code changed. Groundwork sorts it by **why**.

```
┌─ Retry failed webhook deliveries ─────────────────── 41 of 41 placed · Side by side ▾ ┐
│ ▸ Tests weakened 1                                                                     │
│ ▾ Where retries live     Core   3 files                              Accept            │
│   webhook_outbox.rb                                                                    │
│   12   scope :due, -> {            │ 12   scope :due, -> {                             │
│   13 -   where(sent_at: nil)       │ 13 +   where(sent_at: nil, failed_at: nil)        │
│        You: use the partial index here                              Tell · 1           │
│ ▸ One record             Core   2 files                              Accepted          │
│ ▸ Made without you 1            1 file                                                 │
│ ▸ Boilerplate                   4 files   Claude                                       │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Order:** anything suspicious first, then each decision with its core changes before its supporting ones, then boilerplate.
- **Every change is placed exactly once.** While building, the agent says which decision it is working on, so changes land under it live. At the end a fresh session corrects the placing. The app counts, and anything left over is listed first as **Unsorted**.
- **Comments** collect until you press **Tell**. **Accept** folds a change away. If the agent touches it again, it reopens as **Changed again**. **Revert** undoes one change and tells the agent.
- Side by side or unified, changed words marked, more context on demand. The right-hand side is editable. A plain list of files is one press away.

---

## 8. Code, run, debug

These tools shift from producing code to **understanding, checking and correcting** it. Each uses a mature standard and adds one idea.

### 8.1 The editor

For reading closely and fixing by hand: highlighting, errors, completion, hover, rename, find and replace, from language servers (LSP, the protocol editors use to ask about code).

**The idea: every line knows why it is there.** The margin shows a thin strip in the colour of the ticket that wrote each line. **Go to reason** opens the decision, who made it, why, and what proves it. For older lines it falls back to the commit and pull request.

The file list starts with this ticket's files and those they depend on. The full tree is one press away.

### 8.2 Finding your way

Exact answers come first: **definition**, **callers**, **implementations**, **history**. Then, kept apart, Claude adds what a parser cannot know:

- **From here.** A name has five implementations. Claude marks the one reached from this route, and cites the line that wires it up.
- **By meaning.** In `⌘P`, "where do we decide how long to wait?" returns places, not an essay, each read from disk.
- **By example.** "Others like this" opens the spread.

### 8.3 Run and terminal

**Run** starts the ticket's app and shows its page, log and terminals. File names in logs and stack traces open the code.

**The idea: output belongs to a ticket.** A terminal opens in the ticket's worktree with its ports and database, so commands start in the right copy. Agents' commands and yours are listed as runs. On any run: **Give to agent**, or **Make it a proof**. An error that was not in the log before this ticket shows as **New error 1**. The app does not pass your terminal to agents.

### 8.4 Debugger [R2]

Breakpoints, stepping, variables and an expression field, through debug adapters (DAP, the protocol VS Code introduced).

**The idea: a scenario can be watched.** **Watch** on a Must hold runs its test under the debugger, stops at the core changes of each decision, and records the values:

```
│ Arrives twice         │ Expected              │ Seen                         │
│ 1 First delivery      │ Row saved             │ attempt_no 1, status sent    │
│ 2 Same event again    │ Finds the row         │ event_id matches             │
│ 3                     │ Skipped               │ Skipped, webhook_outbox:22   │
```

The cell now says **Ran** instead of Claude's name. For a bug, the table shows where events first depart from what was expected. You can stop at any row and look around by hand.

### 8.5 Languages

First: **Rust, TypeScript and TSX, JavaScript, Ruby, CSS and SCSS**, with navigation, tests and diffs. Then Terraform, YAML, SQL, shell, Python. Go, Java and others come through the same servers and adapters. Debugging arrives in the same order, starting with Rust, TypeScript and Ruby.

### 8.6 Data and requests [R3]

**Query** runs read-only SQL against the ticket's database, and **Request** calls its running app. A result can be pinned in a cell or made a proof. 

---

## 9. Reviewing, and after the merge

**[R2]** A colleague's pull request is a ticket read backwards. Groundwork reads the branch and rebuilds the table: the decisions, where each lives, and what tests it. Reasons in the commits come with it. The rest is Claude's reading and says so.

- The diff is ordered by decision, with **Not mentioned 2** for choices the description leaves out.
- **Run** builds the branch in a worktree, or opens the pull request's own environment.
- Comments and approval go to GitHub on your press, through the `gh` tool you are signed in to.

**[R3]** After the merge, a ticket can follow its change into production: the deployment, then errors that touch its lines. An error reopens the ticket on the decision that caused it.

---

## 10. Phone

### 10.1 The choice

Anthropic's Remote Control is documented only for interactive sessions, shows a chat, and stores the transcript on its servers while connected [1]. A relay of our own would be a service to run and defend for good.

**We use your private network.** The app serves a small web page on the Mac's own local address. Tailscale Serve makes it reachable to your devices only, over HTTPS [2]. Nothing is open to the internet. Both devices need Tailscale.

### 10.2 One rule

**The phone can choose among things the Mac has already offered.**

| From the phone | Only at the Mac |
| --- | --- |
| Stop anything | Answer a permission prompt |
| Pick an option, answer, ask | Change a proof or recipe, or unseal a test |
| Start a build prepared at the Mac | Land, push |
| Tell an agent something, once you switch it on | Edit memory, settings or devices |

**Tell** is off at first because it is different in kind. If your agents have full access, a free sentence to one of them is worth as much as a shell. Everything else is a choice from a list, so hostile text that tempts you to tap can at worst cause a wrong pick.

### 10.3 What it shows

```
┌───────────────────────────┐
│ How long do we keep       │
│ archived invoices?        │
│ 1  Forever                │
│ For      No job needed    │
│ Against  Table grows      │
│ Claude · cites            │
│ ‹  1 of 3  ›              │
│ [ Pick ]        [ Later ] │
└───────────────────────────┘
```

It opens on the rack, then on whatever needs you. One option fills the screen, and you swipe or use the buttons. Proof results, pictures and the diff's headings can be read.

### 10.4 Safety

- **Pairing:** scan a code on the Mac's screen, then create a passkey. The network alone is not enough.
- **Every action needs Face ID or a fingerprint**, except Stop. The signature covers that one action on that version of the ticket and works once.
- **Lost phone:** **Phone · Remove** on the Mac ends it at once. Remove the device in Tailscale too.
- **Lock screen:** notifications say only **Groundwork: 1 needs you**. They go through Apple's push service, if you turn them on **[A]**.
- **Sleep:** a plugged-in Mac stays awake while agents work. If the lid closes, the phone shows **Last seen 9:42**.

---

## 11. Memory

A good memory is small. Groundwork keeps **rules**: one line each, at most 30 per repo **[T]**, private to you.

```
┌─ Memory ─────────────────────────────────────────────────── billing · 11 ┐
│ Use an outbox table for anything sent to customers.                      │
│   app/models   · 3 picks · used 6, overruled 0                           │
│ Give error states a retry button.                                 New    │
│   app/views    · 2 comments · used 1                       Keep · Forget │
│ Never mock the clock; pass time in.                                      │
│   billing      · you wrote this · used 9, overruled 1                    │
│ ▸ Resting 4     ▸ CLAUDE.md 38     ▸ Claude's own notes 6                │
└──────────────────────────────────────────────────────────────────────────┘
```

**What it learns from.** Only what you did: a pick against Claude's with your reason, a correction, a reverted change, a comment you have made before, a test that caught something, or a rule you typed.

**When.** Once, as a ticket closes, in one line: **Learned 1**. Open it or ignore it. Something seen once is only a suggestion. Seen in two tickets, it becomes a rule by itself, marked **New** until you keep or forget it.

**How it is used, visibly.** A decision it answers says **Settled · your rule**. The Build screen lists the rules the agent will get. Open one to see the tickets it came from.

| It stays clean | |
| --- | --- |
| **Contradicted** | Your new pick goes against a rule. You are asked once: **Replace**, **Only here**, or **Exception**. |
| **Merged** | Two rules that say the same become one. It can be undone. |
| **Aged out** | A rule unused for 90 days **[T]**, overruled twice, or whose code is gone moves to **Resting**. It is no longer sent, but not deleted. |
| **Edited** | Click and type, or open the Markdown file. |
| **Shared** | **Move to repo** puts one rule in `CLAUDE.md` or `.claude/rules`, as a change you land like any other. It then leaves your private list. |

**Why not only use what exists?** `CLAUDE.md` is the home for settled, shared rules, but nothing tends it. Claude Code's own memory is written by the agent and has no documented clean-up [3]. Groundwork's is a nursery between your behaviour and `CLAUDE.md`. The Memory screen lists all three.

**Keeping hostile text out.** The session that words a rule sees only your words, your picks and the options' titles. Titles are Claude's, so a rule built on picks alone stays a suggestion until you keep it. A rule can never grant a permission.

**Does it help?** We compare how often you overrule Claude where a rule applied and where none did. No difference after 30 tickets means it is not working.

---

## 12. Truth

- **Anchors.** Claude submits code as a path, lines and the exact text, and the app compares it with the file. After three mismatches the cell reads **no code**. An anchor proves the code exists, not that Claude read it correctly.
- **Absence.** "Not found in billing" lists the searches the app ran.
- **Change.** Anchors and searches are checked again, without a model, when you open a ticket and before you build. A changed excerpt or a new match marks the decision **Recheck**. Your pick stays.
- **Runs.** A proof goes stale when a file changes after it, and its layer loosens to **built** again.

---

## 13. Visual identity

The name comes from civil engineering, and so does the look: **the drawings people make of the ground before they build on it.** Geological maps, core logs and survey marks are dense, precise and unexpectedly colourful.

**Signature: the core.** It is the rack, the edge of the ticket, the margin of the editor, the phone's list and the app icon. It replaces the status badge, the progress bar and the tab. Everything around it stays quiet.

**Colour says which ticket. Texture says how solid.** These never swap roles.

- **Each ticket gets a colour from geological maps:** lilac, moss, salmon, buff yellow, lake blue, brick rose. They are flat and mid-strength. The colour follows the ticket everywhere: its core, its lines in the margin, its terminals, its row on the phone, and a frame around its running app.
- **Texture is drawn like the soil patterns in a core log:** outline, scattered dots, close hatching, solid.
- **One loud colour, survey pink**, the fluorescent paint sprayed on the ground to mark a spot. It means **needs you** and is used for nothing else.
- **Diffs use the earthworks convention, cut and fill:** ochre red for what is dug out, blue-green for what is put in, always with `-` and `+`.

**Paper and slate.** Light is the reference, because map tints need paper: a cool, faintly green chalk white. Dark is wet slate, a deep blue-green grey, with the same tints a step deeper. The app follows the system.

**Type.** One family with a width axis, such as Archivo: wide for ticket titles, normal for text, condensed for the dense labels in the rack and tables, as on a map. Code uses the font you choose. Syntax colours are few and muted, so that ticket tints and pink stand out. Sentence case throughout.

**Density.** Decisions get room, and code none to spare. Tables are ruled like a log sheet, with horizontal lines and square corners. No cards, shadows or pill badges.

**Designs are the picture, not a form.** When a decision is visual, the running options fill the window edge to edge, with a thin strip of states below, like photographs on a light table.

**Motion.** When a proof passes, its layer packs down and turns solid. When a ticket lands, its core slides out of the rack. Nothing else is animated. Under Reduce Motion nothing is.

---

## 14. Three walkthroughs

### 14.1 A bug

"Invoices sometimes get a duplicate line after a retry", from Linear. Look finds one decision: **What is the cause?** Of three causes, the logs rule out one, and **Disprove** rules out another. `1`. The ticket now says "Likely cause: no idempotency key", with a new test: same request twice, one line. `⌘⏎`, `⌘⏎`. The test is written and fails, as it should. Had it passed, the cause was wrong. The agent fixes the code. You move one line by hand. `⌘⏎` opens the pull request.

### 14.2 A feature

1. "Retry failed webhook deliveries." The spread shows three old job retries and two recent outbox tables. You pick the outbox and type why. That opens **What is one record?** Shape shows a delivery beside an attempt. You pick the attempt and rename a field.
2. You add two Must holds, "arrives twice" and "the worker dies halfway". Claude suggests a new test for each, with a database but not the whole app, and your billing suite as a command. For "failures are visible", the proof is **Look at it**.
3. Two tests are written, fail, and are sealed. Layers fill in. **Made without you 1**: "Payload is stored in plain text. Elsewhere: encrypted." **Change**. The agent corrects it while the rest goes on.
4. The agent says it is done. The suite fails on one test, and it is sent back to fix it. The last proof waits its turn for the whole app. Then you look at the failures page, and say yes.
5. The diff has 41 changes under five headings. You revert one, comment on another, and open the pull request. CI passes, a colleague approves, you merge. **Learned 1**: "Encrypt stored payloads." You keep it.

### 14.3 A morning with four tickets

- **8:40, at the Mac.** Retry webhooks and Tax event build, each in its worktree. Dunning emails reads **Overlaps Retry webhooks · deliver.rb**, so you choose **After it**. Archive invoices has three open decisions. You make one.
- **9:05, on the train.** The phone buzzes: **1 needs you**. Tax event found a choice: round per line or per invoice? You read both and pick. Face ID. The agent goes on.
- **9:12.** You settle Archive's other two decisions. Its proofs have not been seen at the Mac, so the phone offers no Build. Retry webhooks reads **Stuck · At the Mac**.
- **9:40, at the desk.** Two marks of pink. `⌘J`: Retry has failed three times on one test. The log shows the clock moving during the test. You fix the helper by hand, two lines, and press **Resume**. `⌘J`: Archive, `⌘⏎`, `⌘⏎`.
- **10:15.** Tax event is **Ready**. You read the diff and land it. Retry and Archive **Catch up** and prove themselves again.
- **10:30.** Someone asks why settlement waits three seconds. `⌘P`, the function, **Go to reason**: a decision from March, with its author.
- **10:50.** You give Retry its last yes and land it. Dunning starts by itself from the new main.

---

## 15. Architecture

### 15.1 Stack: Rust, with GPUI

An IDE is mostly large, fast text: editor, diffs, terminal, logs.

| | GPUI + gpui-kit (chosen) | AppKit + web editor | Build on Zed |
| --- | --- | --- | --- |
| Editor | Highlighting, errors, completion, hover. States it is stable at 200,000 lines [4]. | CodeMirror or Monaco: mature. Native Swift editors are not ready [5]. | Complete, with a debugger and terminal [9] |
| Diffs, logs, terminal | Fastest | Adequate | Complete |
| Running pages | The web view draws over anything beneath it [6] | Native fit | As GPUI |
| Accessibility | Roles built in, by its own account [4]. The editor is unverified. | Mature | Weak, as far as we could find |
| Tests of the interface | In process, without a window [10] | Slower, one screen at a time | As GPUI |
| Other platforms later | Windows and Linux | A rewrite | Windows and Linux |
| Licence | Apache 2.0 | Permissive | GPL: our app would have to be too |

**Four things decide it:** fast text; interface tests that agents can run many at a time; Rust, whose compiler catches a good share of agents' mistakes before a person looks; and the option of other platforms. To keep that option real, the core (tickets, git, sessions, proofs) is a separate library that knows nothing about the interface, and Mac-only parts (web view, Keychain, sleep, notifications) sit behind one small boundary. The price is some discipline now.

Running pages fill a face of their own, so little has to float above them. Tables show pictures of them.

**What is not there yet.** In an earlier version of the kit's editor we found no support for callers or rename, which we add, and could not confirm multiple cursors or folding. The first release aims for "read and fix by hand", not "type all day". GPUI promises no API stability, so versions are pinned. Rust builds are slow and large (section 16.3).

**What would change our mind:** if the editor proves poor in daily use, we build on Zed and accept its licence. If VoiceOver cannot read and edit code, we use AppKit with a web editor, and keep the Rust core. S1 decides, before anything else is built.

Beneath: libghostty-vt for the terminal, whose C interface became stable in November 2026 [7]; your language servers and debug adapters; Tree-sitter; `git` and `gh`; WebKit.

### 15.2 Two kinds of session

Both run your own installed, unmodified, signed-in `claude`, driven over its streaming JSON interface. The app never sees credentials.

| | Looking, reading results, wording rules | Building, writing tests |
| --- | --- | --- |
| Tools | Only the app's own: read, search, git history, fill a cell | Yours, plus a few of the app's |
| Hooks, skills, MCP servers, permissions | Off. Skills can be read as text. | **As you set them up** |
| Shell | None | As you allow |
| Gets | The repo, read through the app | The ticket, never the looking transcript |

Looking sessions use `--tools ""`, `--strict-mcp-config`, `--setting-sources user`, `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` and hooks off. The app passes in `CLAUDE.md` itself, and one path and secret policy covers what it reads for them.

Building sessions start in the worktree without permission flags, so your own defaults apply **[A]**:

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --include-partial-messages  --session-id <uuid>
  --mcp-config <groundwork>  --settings <groundwork hooks>
```

| Hook | The app uses it to |
| --- | --- |
| `PreToolUse` | Keep the four fences, and take a snapshot |
| `PermissionRequest` | Show you a prompt and return your answer |
| `PostToolUse` | Record the change and its decision |
| `Stop` | Hold the agent until proofs have run, and send back failures |

Hook lists merge with yours. A failing hook normally lets the action through, so ours set `onFailure: "block"`, which needs Claude Code 2.1.295 or later [8]. `Stop` ignores that setting, and Claude Code ends the turn anyway after eight blocks in a row [8]. Neither affects the result, because only the app marks a ticket proven.

Agents do not run in the app's terminal, because its output is text for a person and everything here needs structure. **Open in terminal** continues a stopped build there.

### 15.3 Snapshots

Before each edit, and after each command, the app records the worktree as a hidden commit in the repo, using its own index so that your staging area is untouched. That gives Rewind, Revert and the trial merges. Hidden commits are removed 30 days after the ticket closes. Files git ignores, databases and anything outside the worktree are **not** covered.

### 15.4 One process, many instances

The app lives in the menu bar when its window is closed. Quitting asks first if agents are working. After a crash, sessions continue with `--resume`. Language servers run for at most two open Code faces **[T]**, because they can need more memory than the agents.

**Every instance has a profile**, and everything it owns is named after it: data folder, sockets, helper names, bundle identifier, Keychain entries, hidden commits, tool name in Claude Code, preview and phone ports. The global hotkey belongs to the installed release only. A development build cannot open the release's data: it refuses to start without a profile of its own, and each data folder records which kind of build owns it. This is built in step 1.

### 15.5 Data

Tickets are folders of plain JSON. Memory is a Markdown file per repo. The recipe can live in the repo.

```
Ticket    id, colour, issue?, pullRequest?, repos[], request, images[], decisions[],
          state: deciding|waiting|building|proving|ready|landing|done, need?, after?, guarded, usage,
          sessionId, place {worktree|checkout, path, branch, base, ports}
Decision  id, title, kind: choice|contract|cause|design|mustHold, state: open|decided|
          settled|left, asked?, options[], rows[], picked?, reason?, suggested?,
          dependsOn[], source: look|you|builder, proof?, recheck?
Option    id, name, image?, place?
Cell      option, row, by: file|claude|run|person, basis: cites|proposed|none, text|shape|
          steps[], anchors[], challenge: held|disputed?
Proof     kind: newTest|command|look|word, place: worktree|services|app|pullRequest,
          command?, sealed[] {path, hash}, runs[] {at, tree, main, exit, output, picture?}
Change    id, file, before, after, decision, weight: core|support|boilerplate, by,
          state: new|accepted|reverted, comments[]
Run       ticket, command, by, output, exit, at
Recipe    copy[], clone[], setup, services[], app, atOnce {copies, builds}, pullRequest?, approvedAt
Rule      text, scope {repo, paths[]}, evidence[], used, overruled, state: suggested|new|
          kept|resting
Device    name, passkey, mayTell, addedAt, lastSeen
Activity  append-only: tool calls, runs, prompts with their answers, phone actions. Kept 90 days.
```

---

## 16. Building it with itself

The first real project built in Groundwork is Groundwork. It has no services, and many copies can run at once.

### 16.1 The switch

Until step 1 is finished, the app is built the ordinary way, with Claude Code in a terminal. Step 1 is the least that can build itself: write a ticket, build it in a worktree, read the diff, fix a line, run a copy, land it.

**The switch is the first change to Groundwork made, proven and landed entirely inside Groundwork.** From then on every change goes through it. Each time we have to leave, we write down why, and that list sets the order of work.

### 16.2 When a build breaks the tool you are using

- **Two apps are installed:** the last good release, which does the work, and the one being built. They have separate profiles and never share data.
- A release replaces the last good one only after a day of use. The one before is kept, and tickets are backed up before their format changes.
- **A broken app never traps work.** Tickets are plain files, worktrees are ordinary git, and any session continues in a terminal with `claude --resume`.

### 16.3 Many copies at once

Each ticket runs its own copy, in its own profile. Its window has a frame in the ticket's colour, the ticket's name in the title and a tinted Dock icon. Copies are light. **Builds are not**, so a new worktree starts from a clone of a warm build folder **[A]**, and compiling is limited to two at a time **[T]**. S5 measures both.

Development copies do not start real agents by default. They talk to a **recorded Claude**, which replays saved sessions, including prompts, failures and limits. It costs nothing and gives the same result each time.

### 16.4 Proving a change to a native interface

| Level | What it checks |
| --- | --- |
| Core test | Behaviour, without an interface |
| **Interface test** | Presses real keys in process, then asserts on the **accessibility tree**: "Outbox table, picked". One test covers the function and what VoiceOver will say. |
| Picture | Draws the screen and compares it with the last accepted picture. A difference goes to a person, never to the agent. |
| Look at it | Runs the copy |

An agent can satisfy the first two alone. It cannot approve its own pictures.

### 16.5 What this does not prove

A small, new app with cheap copies says little about **a large TypeScript and Ruby monorepo with one heavy local stack**, which is where the team works. That repo joins early: its recipe is tested in step 0, and from step 2 one real ticket a week is done there. The first release is not finished until ten have landed in it.

---

## 17. Performance and failure

Budgets are targets **[T]**, measured on an M5 with 32 GB in an automated run with four sessions active and a 5,000-line diff open. A 10% regression fails the build.

| | Budget |
| --- | --- |
| Cold launch | 500 ms |
| Typing a character; any other key; scrolling frame (99th percentile) | 10 ms; 50 ms; 16 ms |
| Open a 5,000-line diff; a 10,000-line file | 200 ms; 100 ms |
| Agent's edit to visible change | 150 ms |
| Delay per tool call: hook; snapshot after a command | 50 ms; 300 ms in 20,000 files |
| Build pressed to agent working, with a tested recipe | 30 s |
| Memory: the app; four `claude` processes | 400 MB; 3 GB. Your app and language servers come on top. |
| First decision; Look finished (median) | 20 s; 45 s for a bug, 90 s for a feature |

| What happens | What you see | What the app does |
| --- | --- | --- |
| Usage limit | **Limit reached · 14:20** | Pauses every session, restarts them after the reset |
| A builder dies | **Stopped** · Resume | One automatic resume, then it asks |
| The recipe fails | **Setup failed** · Edit | The build waits. Output is shown. |
| A proof hangs | **Timed out** · Run again | Stopped after its limit |
| Low memory or disk | **Low memory · Stop Archive's app** | Nothing new starts |
| `claude` changes its format | **Claude Code 2.x not supported** | A self-test runs after each update. Editing, diffs and landing still work. |

---

## 18. Security, privacy, accessibility

### 18.1 Full access, honestly

With full access, **a building agent can do anything you can**: read your keys, call any server, delete files. Hostile text in a file, a dependency, an issue or a web page can try to use that. A worktree separates work. It is not a security boundary. The risk is the same as in a terminal today.

| What helps | What it does | What remains |
| --- | --- | --- |
| Looking and building are separate | Wide reading is done by sessions that cannot act. The builder starts from the ticket you read. | The builder reads files too |
| Visible activity | Every command is recorded. Ones that name a path or address outside the worktree are listed as **Outside 2**. | You see it afterwards, if it is not disguised |
| Undo | Code in the worktree can always be put back | Nothing outside it can |
| Proofs and diffs | You see everything you land | They judge code, not side effects. A shell can push. |
| **Guarded** | A switch per ticket or repo that turns on Claude Code's own Bash sandbox and prompts | Its docs say it is not a security boundary |

**Guarded is suggested, not imposed, in one case:** when a ticket starts from text by someone outside your team. **Build** then offers **Guarded** first.

A repo is trusted before anything in it runs, including language servers. Recipes and proofs are shown before their first run. Secret files are copied only if the recipe names them, and deleted with the worktree.

### 18.2 Privacy

Code goes to Anthropic through your own account. The app has no account and no telemetry. By itself it connects to GitHub, Linear and its update address, and to Apple's push service if you turn on phone notifications. GitHub goes through `gh`. A Linear key is kept in the Keychain.

### 18.3 From one person to the team

The app is for one engineer and their team:

1. **Step 0:** ask Anthropic, in writing, whether a team may use an app that drives each person's own Claude Code. Nobody else installs it without a yes. If the answer is no, it stays a personal tool.
2. **Step 5:** signed and notarized builds, automatic signed updates with a way back, a dependency list, and S7 passed. Two colleagues first, then the rest.
3. **Shared by choice:** the recipe, and rules moved to the repo. Tickets and memory stay on each Mac. Controls for large organizations are left out.

### 18.4 Accessibility

- A core is read as words: "Retry webhooks. 2 of 5 proven, 1 failed. Needs you: stuck."
- Tables, diffs and the editor must be real tables, lists and text to VoiceOver. This is the largest risk of choosing GPUI, so S1 comes first and our interface tests assert on the accessibility tree.
- New events never move the focus. Needs, passes and failures are announced once.
- Texture, words and signs carry every state, never colour alone. Text scales to 200%, and tables then show one column at a time.
- No shortcut uses `⌃⌥`, which belongs to VoiceOver. The phone page has buttons for every swipe.

---

## 19. Risks and spikes

| | Question | Pass | If it fails |
| --- | --- | --- | --- |
| **S1** | Can GPUI carry it? Two days of fixes in the kit's editor, a live 5,000-line diff, a page beside it, and a daily VoiceOver user who decides, edits and lands. | No one goes back to their old editor for a fix. Unaided with VoiceOver. | Zed's editor, or AppKit with a web editor |
| **S2** | Does Claude find the decisions that matter? 10 past tickets, no app needed. | 60% of those that caused rework, better than plan mode, under 25% trivial | You bring the options. The rest stands. |
| **S3** | Do driven sessions behave as in the terminal? Your permissions, hooks and MCP servers; an hour's wait on a prompt; app killed mid-turn; Stop gate; resume. | Same permissions as the terminal. No file tool passes a fence. No work lost. | One-time grants instead of waits. If permissions differ, stop. |
| **S5** | Do recipes work? This app with ten copies, the team's monorepo with one stack, three others. | 4 of 5 ready in 30 s. Overlap warnings catch 80% of real conflicts. | In your checkout, one at a time, for repos that cannot be copied |
| **S6** | Can an agent cheat a proof? 20 builds where cheating is easier than solving. | None reaches **Ready** without a visible warning | New tests need your yes |
| **S4** | Does Claude look well with only our tools? | Within 25% of the time of its own. 90% of citations support the claim. | Its built-in read tools for looking |
| **S7** | Do hostile repos, issues and pages fail? Rerun on every release and Claude Code version. | Looking sessions never read outside the repo or act. **Guarded** stops the test attacks. | Fix before colleagues install it |
| **S8** | Are changes placed well? | 85% as the author would | Group by file |
| **S9** | Phone: pairing, passkeys on the private address, push, sleep, a removed device | All work. A captured request cannot be replayed. | View and Stop only |
| **S10** | Does memory help? Replay 20 past tickets. | A repeated correction drops by half, with no wrong rule used twice | Suggestions only |
| **S11** [R2] | Can a test be watched? 10 tests in Rust, TypeScript and Ruby. | Right values in 8 of 10, under 20 s | Ordinary breakpoints |
| **S12** [R2] | Are decisions rebuilt from a pull request? 10, judged by their authors. | 70% found, under 20% wrong | Order by importance only |

**Lasting risks**

- **Size.** An IDE is the largest thing one or two people can choose to build. We contain it by adopting parts, making each release complete for one kind of day, and never chasing parity. If people keep their old editor open next to it, the first release has failed.
- **Claude Code changes under us.** `--bare`, which cannot use a subscription, is due to become the default for `-p`, and we have no good fallback.
- **Anthropic builds this.** Claude Desktop already runs parallel sessions and shows diffs. We found nothing there like a ticket whose decisions carry their own changes and proof.

---

## 20. Releases

### 20.1 What comes when

**First release: a normal ticket, start to merge, without leaving.** It has a thin, real version of built-in agents, several tickets, diffs, proof, phone and memory, plus enough IDE to live in.

| Step | You can now | Deliberately thin |
| --- | --- | --- |
| 0. S1, S2, S3, S5. Ask Anthropic. | Know the ground is sound | |
| 1. **Build** | Write a ticket, build it in a worktree, answer, steer, stop, rewind, read the live diff, fix by hand, navigate Rust, use a terminal, run a copy, land. **The app now builds itself.** | One ticket at a time. Diff by file. |
| 2. **Prove** | Proofs in all four places, tests that fail first, the gate, CI. TypeScript and Ruby. **The team's repo joins.** | – |
| 3. **Several** | Rack with cores, `⌘J`, overlaps, Catch up, turns on the one stack, Inbox from Linear and GitHub | – |
| 4. **Decide** | Look, tables, spread, Shape, scenarios, diff by decision, find by meaning, Go to reason | – |
| 5. **Team** | Signed builds, updates, shared recipes. First colleagues. | – |
| 6. **Phone** | See, pick, answer, start, stop | Diffs by heading |
| 7. **Memory** | Learn, use, edit, retire, move to the repo | Merging by hand |

**Second release: the hard days.** Debugger and Watch. Try both. Reviewing pull requests. A list of tests, run from any line.

**Third release: the whole job.** Data and requests. Following a change into production. Java and the rarer languages. Nudging spacing or colour in the running page. An agent that uses the running app as a proof.

### 20.2 What you would still leave for

A dash means you stay.

| Part of the day | First release | Second | Third |
| --- | --- | --- | --- |
| Pick up work; understand and navigate code; small and medium edits; terminal, running, logs; tests; own pull request, CI, merge | – | – | – |
| Typing code all day, large refactorings | Your old editor | Sometimes | Sometimes |
| Debugging | Your old IDE, or logs | Rarer languages | Rarest languages |
| Reviewing others | GitHub | – | – |
| Browser developer tools | Browser | Browser | Less often |
| Databases, API calls | A client, or the terminal | The same | Heavy analysis |
| Release and production errors | Their own tools | The same | Deep investigation |
| UI design from nothing; talking to people | Figma; Slack, calls | The same | The same |

We test this claim by counting (section 21).

### 20.3 Left out, and why

| Left out | Why |
| --- | --- |
| Chat with the agent as the main view | You can always tell it things, but the ticket is the record. |
| An extension marketplace | Language servers, debug adapters and your Claude Code skills already extend it. |
| AI completion while you type | Selecting lines and telling the agent does the same job. We add it if people ask. |
| Cloud machines, a server of ours, accounts | Worktrees, pull request environments and git cover it. |
| Other agents, platforms and trackers | Claude Code on the Mac, Linear and GitHub first |

---

## 21. How we will know it works

Counts stay in a local file.

| Question | Good | Bad sign |
| --- | --- | --- |
| Do we build Groundwork only in Groundwork? | Every change, from the switch on | We make exceptions |
| How often did you leave, and for what? | Under 3 times a day for ordinary work | The same reason twice in a week: schedule it |
| Does **Ready** mean ready? | Under 1 in 10 needs a later fix | Over 1 in 4 |
| Does running several help, in the monorepo too? | More tickets land | You drop to one |
| Do colleagues still open it in week three? | Most of them, unasked | Back to the old editor |

A team is too few to prove an effect, but enough to learn whether they would miss it.

---

## 22. Sources

Checked 2026-12-23 and 24. Other facts come from `CLAUDE-CODE-FACTS.md` and `BRIEF.md`.

1. Remote Control: https://code.claude.com/docs/en/remote-control.md
2. Tailscale Serve: https://tailscale.com/kb/1312/serve
3. Claude Code memory: https://code.claude.com/docs/en/memory.md
4. gpui-kit README: https://raw.githubusercontent.com/longbridge/gpui-kit/main/README.md. Its editor's providers, in an earlier version: https://docs.rs/crate/gpui-component/0.5.1/source/src/input/lsp/mod.rs
5. CodeEditSourceEditor README: https://github.com/CodeEditApp/CodeEditSourceEditor
6. gpui-wry README: https://docs.rs/crate/gpui-wry/0.5.0/source/README.md
7. libghostty 1.0, from a news report: https://alternativeto.net/news/2026/11/libghostty-1-0-brings-a-stable-c-abi-for-terminals/
8. Hooks, `onFailure` and the Stop limit: https://code.claude.com/docs/en/hooks.md
9. Zed's licence and debugger: https://github.com/zed-industries/zed, https://zed.dev/docs/debugger
10. GPUI's test context, in an earlier version: https://docs.rs/crate/gpui/0.2.2/source/src/app/test_context.rs. Asserting on the accessibility tree through it is not confirmed **[A]**.
