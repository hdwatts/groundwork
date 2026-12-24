# Groundwork: product and engineering plan, v7

*A working name, without a trademark search. It avoids "Claude Code", as Anthropic's terms require.*

**[A]** marks an assumption we have not verified. **[T]** marks a target we chose. Bracketed numbers refer to section 22. Names, code and figures in the examples are invented. **[R2]** and **[R3]** mark the second and third release (section 20). Everything unmarked is in the first.

---

## 1. The thesis

Editors were built around files, because typing code was the work. Now agents type most of it. They make decisions you never see, say "done", and leave you to find out whether either was right.

**Groundwork is an IDE built around the ticket. A ticket is a list of decisions, and each one is carried all the way through: you decide it, an agent builds it, the app proves it, and what you taught it on the way is remembered.** The rest of an engineer's day happens around that line: editing, a terminal, running, debugging, reviewing, merging.

| Decision | Decided | Built | Proven |
| --- | --- | --- | --- |
| Arrives twice | Delivered once | 2 files | Test passed, 14:02 |

Open **Decided** to compare options. Open **Built** to see the changes made for that decision, and only those. Open **Proven** to see what was run and what it said. And from any line of code, go back the other way, to the decision that put it there.

### 1.1 What makes it different

- **From an editor with an agent in a side panel:** work is organised by what you decided, not by files or by what was said.
- **From apps that run many agents:** they show sessions, not what is settled, proven, and in need of you.
- **From an agent's own "done":** the app runs the proof and notices if a result is changed behind its back (section 18.1).

### 1.2 Principles

1. **Every statement says who made it:** a file, Claude, a test run, you, or a colleague.
2. **Nothing is done because an agent says so.**
3. **Agents work in their own copy.** Your checkout changes only when you type in it or land a ticket.
4. **Changes to code can be undone**, one at a time or all at once.
5. **You can always go on.** An open decision or a missing proof never blocks you. It is shown as what it is, and recorded.
6. **Having to leave for ordinary work is a gap.** Section 20.2 lists the ones that remain.

---

## 2. Effort in proportion

There are three ways to work, and each can grow into the next:

- **Just type.** Open a file in your checkout, change it, commit.
- **A session.** Talk to an agent, with no decisions or proofs. **Make ticket** keeps what it found.
- **A ticket.** The number of decisions sets the ceremony. A small one has none.

Claude proposes a decision only if at least two options are reasonable **in this repo**, someone would notice the difference, and nothing already settles it.

| A decision is | Meaning |
| --- | --- |
| **Open** | Yours to make. At most seven, costliest to reverse first. If you asked someone, their name is on it. |
| **Decided** | You picked. |
| **Settled** | A repo convention, `CLAUDE.md` or your own memory answers it. The source is attached. |
| **Left to Claude** | You passed, or it fell below the limit. The builder chooses and reports. |

A decision can depend on others and opens once they are made. Changing one marks its children **Recheck**.

**Must hold** is the other kind of line: something that has to be true at the end, such as "Arrives twice: delivered once". It has a place for a proof.

---

## 3. The window

### 3.1 The rack: several tickets at a glance

Before anything is built on a piece of ground, engineers drill out a **core**: a column of earth that shows, layer by layer, what is solid. Every ticket is drawn as one, upright.

```
┌ billing ───────────┬──────────────────────────────────────────────────────────────────┐
│ Needs you 2        │ Retry failed webhook deliveries                                   │
│ █                  │ Building · 9 files · 212k tokens                Stop · Land · ··· │
│ ▓  Retry webhooks  ├──────────────────┬────────────────────┬─────────┬────────────────┤
│ ▓  1 open          │                  │ Decided            │ Built   │ Proven         │
│ ░                  ├──────────────────┼────────────────────┼─────────┼────────────────┤
│ ┄                  │ █ Arrives twice  │ Delivered once     │ 2 files │ Test passed    │
│ ░                  │                  │                    │         │ 14:02          │
│ ┄  Archive         │ ▓ Where retries  │ Outbox table       │ 3 files │ No proof       │
│ ┄  2 open          │   live           │                    │         │                │
│ Working 1          │ ▓ One record     │ An attempt         │ 2 files │ No proof       │
│ █  Tax · proving   │ ░ Give up after  │ 24 hours           │ Now     │ Test, fails    │
│ Waiting 1          │                  │                    │         │ as it should   │
│ ░  Dunning         │ ┄ Who sees       │ Open               │         │                │
│    after Retry     │   failures       │                    │         │                │
├────────────────────┼──────────────────┴────────────────────┴─────────┴────────────────┤
│ Your checkout      │ Made without you 1 · Settled 3 · Left to Claude 1                 │
│ Inbox 6 [R2]       ├──────────────────────────────────────────────────────────────────┤
│ Memory · Recipe    │ Ticket   Code   Changes 41   Run                  Tell the agent / │
└────────────────────┴──────────────────────────────────────────────────────────────────┘
```

Each layer is one line of the ticket, and its texture says how solid it is: **open** is an empty outline, **decided** is loose, **built** is packed, **proven** is solid. A failed proof is a crack. The same core runs down the edge of the ticket at full size.

The rack is sorted into **Needs you**, **Working**, **Waiting** and **Ready**. Each ticket shows one reason: **2 open**, **Allow?**, **Test failed**, **Stuck**, **Conflicts 1**, **2nd for the app · ~12 min**.

**`⌘J` jumps to the next thing that needs you**, in any ticket, and puts you on the exact row or question. Answer it, press `⌘J` again. This is how one person handles five tickets. Nothing takes the focus while you type or read. If you are in another app, you get one notification.

### 3.2 Four faces

Everything in the rack has the same four faces. Below the tickets are four fixed entries: **Your checkout**, **Inbox [R2]**, **Memory** and **Recipe**. That is the whole app.

| Face | Holds |
| --- | --- |
| **Ticket** `⌘1` | Decisions, and what became of each |
| **Code** `⌘2` | The editor, opened on this ticket's files |
| **Changes** `⌘3` | The diff, and landing |
| **Run** `⌘4` | The app, logs, terminals, **Activity** (what the agent did), and the debugger **[R2]** |

`⌥⌘1` to `⌥⌘4` open a face beside the current one. `⌥⌘↑` and `⌥⌘↓` move a ticket in the rack, which also decides who builds next. Each ticket comes back exactly as you left it, with one line on what happened since.

| Key | Action |
| --- | --- |
| `⌘⏎` | The next step, named on the button: **Look**, **Build**, **Land** |
| `⌘J` | Next thing that needs you |
| `⌘P` | Find files, names, text, decisions |
| `⌘K` | Every other action: type a few letters |
| `⌘.`, `⌘Z` | Stop, undo |
| `/`, `Space`, arrows, `1` to `4`, `0` | Outside a text field: tell or ask, open, move, pick, leave it to Claude |

One setting replaces the unmodified keys, except arrows and `Space`, with modified ones. Shortcuts can be changed.

### 3.3 Starting

**New** opens a field: type, paste, drop an image, or paste a Linear or GitHub link. **Look** finds decisions. **Build** goes straight to building. **Talk** starts a session. `+` adds more repos to read. **Bring in session** continues one from your terminal. Its uncommitted changes are copied into a new worktree, and your checkout is left alone.

**Inbox [R2]** lists issues assigned to you and pull requests waiting for your review. First run opens a finished sample ticket with its textures named, then **Choose a repo**.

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
- **Rows that are always there:** your repo's own examples, **For**, **Against**, **Touches**. Stored data and contracts add **Shape** (the schema or interface each option would create, up to 40 lines, editable), **Old and new together** and **Rolling back**. A bug's options are its possible causes.
- **Ask** adds a row, answered for every option: "What if the worker dies halfway?" `+` adds an option, from text or a picture.
- **Claude's pick stays hidden** until you ask for it or pick. After you pick, **Why** takes your reason, or stays empty.
- **Edit** puts your own words in a cell, under your name.
- **Explain** works on any word, cell, proof, line of code or change, everywhere in the app. It answers in a few plain sentences about this repo, and points at lines. It keeps nothing.

`Space` on a code cell opens **the spread**: every example of each pattern, side by side, cut to the enclosing function, with the pattern's lines marked.

### 3.5 Try both

**Try both** builds each option for real, in its own worktree, with its own agent. The button shows the estimated cost.

**What does it look like?** The options are the screen: running, edge to edge, with a thin strip naming the option and the state.

- **Hold `⌥⌘→` to see the other, release to come back**, or press `⌥⌘←` to switch and stay. With three options, "the other" is the one you saw last, and `1` to `3` on the strip choose. The switch is instant and in place. Your typing and clicks go to both, so they stay in step **[A]**. All other keys belong to the page.
- **It uses the smallest thing that runs.** Where a repo has component stories, each option's agent writes one, a whole page where it can, from the repo's existing sample data. Two can then be live even if the whole app cannot run twice. Otherwise two copies of the app, or turns on the one stack.
- States come from the stories: empty, many, loading, failed, hover, dark, narrow, large text, keyboard only.
- **What differs** says it in words, for people who cannot see the flip and for exact values: "Row 48 → 36 px", and any change in roles, names or focus order.
- **Wipe**, off by default, drags a divider across the two. **Open both in browser** covers other engines.

**How is it built?** The diff view puts the two side by side, one row per job the code does: "Decides whether to try again: 1 file against 3". The core difference comes first. What is identical is folded. What Claude calls boilerplate is labelled as Claude's word.

Picking one offers **Build from this**. The other is kept until the ticket lands.

### 3.6 Other people

**Ask someone** posts a question, with its options, as a comment on the Linear issue or pull request, or copies it for Slack. A reply to the comment comes back as a row under that person's name. **[R2]** for the comment; copying works from the start. You still pick.

---

## 4. Building, here

### 4.1 What you see

`⌘⏎` on **Build** shows one screen first: the ticket as the agent will get it, the proofs, the permission mode, the model and effort, and the estimated tokens beside what is left before your limit **[A]**, with a field for this ticket's cap. `⌘⏎` again starts. **I'll build it** gives you the same worktree, sealed tests and gate, without an agent.

While it works, the ticket fills in. The row being worked on reads **Now**. Changes appear under the decision they serve.

### 4.2 Talking to it

| You want to | You do | What happens |
| --- | --- | --- |
| Steer | `/` and type, or comment on a changed line | It arrives when the current tool call ends |
| Use a skill or command | Type it, as in the terminal | It runs in this session **[A]** |
| Interrupt | `⌘.` | The turn ends. **Resume** or **Tell**. |
| Undo | **Rewind** to any point in Activity | The worktree returns to that point. The agent is told. |
| Fix three lines yourself | `⌘2` and type, or use your own IDE | Your edits show as yours, proofs are rechecked, and the agent is told. |

**The agent must report a choice the ticket does not cover.** If it is cheap to reverse, it picks one and the line appears at once under **Made without you**, with **Accept** or **Change**. If it is costly, it becomes an open decision, and the agent works on something else or waits. It stops before anything you asked a person about.

### 4.3 Permissions are yours

A building agent runs with **your Claude Code set-up**: permission mode, rules, hooks, skills, MCP servers. The Build screen names the mode, for example **Full access**, and lets you change it for this ticket.

Claude Code's default mode differs between a terminal and the way we drive it, so the app works out what your terminal would start in and passes that every time [1].

It adds four fences, to keep tickets apart and proofs honest: an agent's file tools cannot edit your checkout, another ticket's worktree, a sealed test, or Groundwork's own data. **A shell command can walk past them** (section 18.1). Agents are told not to push, and a plain `git push` is refused unless you turn on **Agents may push**.

**When a prompt comes**, it is a need like any other: the exact command, why it was not covered, and **Allow once**, **Always in this repo** (passed to every session here), **Always everywhere** (written to your Claude Code settings) or **No**. A prompt waits as long as you do. If the wait ends for technical reasons the answer is no.

### 4.4 When it stops

The builder stops when it has nothing left to do, when it needs you, or when it is **Stuck**: three rounds without a new proof passing, or the same command failing three times **[T]**. **Stuck** shows the failure, Claude's reading of the likely cause, and what to check first, with **Ask someone** (the failure attached) and **Open in my IDE**.

**Ready** means that every proof has passed and every line that needs a person's yes has one. Lines without a proof are counted beside it: **Ready · 2 without proof**. A test that was already flaky before the build is shown, but does not hold a ticket back.

---

## 5. Several tickets at once

### 5.1 A worktree per ticket

Each building ticket gets a git worktree: a second working folder on its own branch. A ticket's diff is its branch, its proof tests that ticket and nothing else, and undoing it means deleting a folder.

### 5.2 The recipe

A fresh worktree lacks dependencies, secret files, ports and a database. One **recipe** per repo supplies them, and says what the machine can hold:

```
┌─ Recipe ───────────────────────────────────────────── billing · last run 24 s ┐
│ Copy            .env.local, CLAUDE.local.md          from .worktreeinclude      │
│ Clone           node_modules, vendor/bundle                                     │
│ Set up          pnpm install --offline; bin/setup --skip-server                 │
│ Services        Tests need  postgres, redis              one set per ticket     │
│ Whole app       bin/dev                                  at once  1             │
│ Pull request    preview environment, label "preview"                            │
│                                                                    Test · Edit  │
└─────────────────────────────────────────────────────────────────────────────────┘
```

- Claude drafts it. You approve it once, and again if a command or a script it calls changes. It can be committed, so the team shares it.
- **Clone** uses the Mac's copy-on-write files: 5 to 6 seconds for 20,000 files in our test. An offline install afterwards repairs links.
- **At once** is the repo's own limit. A small app might allow ten, a large local stack only one. Tickets, and your checkout, then take turns, and the rack shows place and expected wait.

Worktrees live outside the repo and are deleted when a ticket is merged or discarded.

### 5.3 Overlaps and conflicts

- **Before a build**, the **Touches** rows of active tickets are compared. **Overlaps Retry webhooks · deliver.rb** offers **Build now** or **After it**. After it waits for the merge, which can take a day, so it also offers to start from the other branch once that is **Ready**.
- **During a build**, git trial-merges each branch with main and the others, touching no files, in 0.05 seconds in our test. A real conflict shows as **Conflicts 1**, with the decision behind each side.
- **After one lands**, the others offer **Catch up**: their agent merges the new main, and the quick proofs run again. Whole-app proofs wait for landing, so the one stack is not used up by repeats.

Three agents build at once by default **[T]**.

### 5.4 Landing

**Land** merges the latest main into the worktree and runs every proof. If they pass, it does what this repo is set to: **Open pull request**, the default, or **Merge**. If not, the ticket goes back to **Needs you**. **Land anyway** is always there. The pull request or merge commit then names the missing or failed proof.

The pull request's description lists the decisions, your reasons and the proofs, so they survive a squash merge and reach colleagues without Groundwork. The ticket stays in the rack. **CI is one more proof**: a failure brings it back with the log and **Fix**. **[R2]** Review comments arrive as rows under their author's name, and you reply and resolve from there.

---

## 6. Proof

### 6.1 Chosen before the build

Claude suggests a proof for each Must hold during the Look, from the commands your repo already uses, with one line on **what it would not catch**. You see and edit them before you press Build. Any decision can have one. For **Old and new together** it suggests main's existing tests against the new schema.

| Proof | Passes when | Drawn as |
| --- | --- | --- |
| **New test** | It fails before the build and passes after | Solid |
| **Command** | It passes. It is also run before the build, so an old failure is not blamed on the ticket. | Solid |
| **Look at it** | You say yes to what the app shows, beside the picture from before | Solid, with your initial cut out |
| **Your word** | You say yes | Solid, with your initial cut out |

A line without one reads **No proof** and stays packed, with a finished edge.

### 6.2 Where it runs: the cheapest place that proves the point

| Place | Good for | Cost |
| --- | --- | --- |
| **Worktree** | Logic, types, components in isolation | Seconds, any number at once |
| **Some services** | Database and queue behaviour | A few containers per ticket |
| **Whole app** | A flow through everything | Takes turns if only one fits |
| **Pull request's environment** [R2] | The same, without your Mac | Minutes, and a pushed branch |

Claude proposes the cheapest. "Arrives twice" needs a database, not the whole app.

### 6.3 Who runs it, and when

**The app runs proofs, not the agent.** They run before the build and at landing. In between, the quick ones run each time the agent ends its turn. Whole-app proofs run only when those pass and the agent says it is finished. If one fails, the app sends the result back as the next message. Nothing the agent says changes the ticket's state.

### 6.4 Weak and gamed checks

- **A separate session writes the new tests**, from the Must hold and the Shape, before the builder starts.
- **The test has to fail first**, on its assertion, not because something is missing. The test writer may add empty stubs.
- **Then it is sealed.** The app compares it before every run. If the agent thinks a test is wrong, it asks, and you see the change.
- **Existing tests are watched.** A removed assertion, a skipped test or an updated snapshot goes to the top of the diff as **Tests weakened 1**.
- **A flaky test is named.** A failure is run again. If results differ, the line reads **Flaky · 3 of 5**, and never proven.
- **A fresh session reads the result** against your decisions and looks for special-casing. It says **Kept**, **Broken** or **Unclear**, citing changed code. That is Claude's word, and never makes a layer solid.

A test can be honest and still too weak, and code can be written to fool its test runner. You see every test before you land.

---

## 7. Diffs

A diff sorted by file tells you where code changed. Groundwork sorts it by **why**.

```
┌─ Retry failed webhook deliveries ─────────────────── 41 of 41 placed · Side by side ▾ ┐
│ ▸ Can run code 1                package.json scripts                                   │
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

- **Order:** first what needs suspicion, which is weakened tests and files that make code run (hooks, package scripts, CI, agent settings, the recipe). Then each decision, core changes before supporting ones. Then boilerplate.
- **Every change is placed exactly once.** While building, the agent says which decision it is working on, so changes land under it live. At the end a fresh session corrects the placing. The app counts, and anything left over is listed first as **Unsorted**.
- **Comments** collect until you press **Tell**. **Accept** folds a change away. If the agent touches it again, it reopens as **Changed again**. **Revert** undoes one change and tells the agent.
- **Interface changes** show before and after pictures, where the repo has stories.
- Side by side or unified, editable on the right. A plain list of files is one press away.

---

## 8. Code, run, debug

### 8.1 The editor

For reading closely and fixing by hand, with highlighting, errors, completion, rename and several cursors, from language servers (LSP).

**The idea: every line knows why it is there. Go to reason** opens the decision, who made it, why, what was rejected, and what proves it. A mark in the margin, with the ticket's name, shows lines that have one. Others fall back to the commit.

**Open in my IDE** (`⌘O`) opens the same file and line, in the ticket's worktree, in IntelliJ, RubyMine, VS Code, Cursor or Zed.

### 8.2 Finding your way

**Definition**, **callers**, **implementations**, **history** come from the language server and say what they miss: "12 callers · dynamic calls not covered". When a name has several implementations, Claude can mark the one reached from here, citing the line that wires it up. **[R3]** `⌘P` takes a question: "where do we decide how long to wait?"

### 8.3 Run and terminal

**Run** starts the ticket's app and shows its page, log and terminals. File names in logs and stack traces open the code.

**The idea: output belongs to a ticket.** A terminal opens in the ticket's worktree with its ports and database. Agents' commands and yours are listed as runs. On any run: **Give to agent**, or **Make it a proof**. An error that was not in the log before this ticket shows as **New error 1**. **Run test** works from any test's line.

### 8.4 Debugger [R2]

Breakpoints, stepping, variables and an expression field, through debug adapters (DAP). Ruby and TypeScript first, then Rust.

**[R3] The idea: a scenario can be watched.** **Watch** runs a Must hold's test under the debugger, stops at each decision's core changes, and sets seen values beside expected ones, step by step.

### 8.5 Languages

First release: **Rust, TypeScript and TSX, JavaScript, Ruby, CSS and SCSS**. Second: Terraform, YAML, SQL, shell, Python. Third, through the same servers and adapters: Go, Java and others.

---

## 9. The team [R2]

### 9.1 One file does three jobs

A ticket can be written to a file in the repo, `.groundwork/tickets/2026-12-retry-webhooks.md`: each question, its options, the pick, the reason, the evidence with its commit, and the proofs.

| Job | How |
| --- | --- |
| **Hand over** | Commits the file and any unfinished changes to the ticket's branch, and pushes. Your copy stops and reads **With Dana**. Dana opens the branch, and the ticket is in the rack there. Proofs run again, and earlier picks read **from file**, with the commit's author, because anyone can write a file. |
| **Remember why** | On landing, **Keep the record** leaves the file in the repo. **Go to reason** then works on every Mac. Tickets landed earlier can be kept too. |
| **Answer without the app** | The same text goes into an issue comment (section 3.6). |

It is your choice each time, or per repo. It holds no memory, transcript or session.

### 9.2 Records go stale, and say so

A record keeps its original evidence, pinned to its commit, and is tied to the lines that landed. When main moves, the app checks those lines, without a model. If they have changed, **Your checkout** shows **Recheck 2**, and **Go to reason** says **Changed since**.

### 9.3 Reviewing a colleague's work

The first version is plain: the pull request opens in the rack with its diff, comments and approval through `gh`, and **Run** in a worktree. If it carries a ticket file, the diff is grouped by decision. **[R3]** Where there is none, Claude rebuilds the decisions from the branch, says that they are its reading, and lists **Not mentioned 2**.

---

## 10. Phone [R2]

### 10.1 The choice

Anthropic's Remote Control is documented only for interactive sessions, shows a chat, and stores the transcript on its servers while connected [2].

**We use your private network.** The app serves a small web page through Tailscale Serve, over HTTPS [3]. It is not open to the internet, but everyone your Tailscale network lets in can reach it, so the network is not the lock.

### 10.2 What it can do

**Read, pick, say yes to a picture, and stop.** Nothing else. Everything that needs more reads **At the Mac**.

A pick is still an instruction to an agent that may have full access, and its wording may come from a repo. So the phone shows exactly the words the agent will receive, and the app sends those and nothing more.

It opens on the rack. One option fills the screen, with **Pick** and **Later** below it.

### 10.3 Safety

- **Pairing:** scan a code on the Mac's screen, add the page to the Home Screen (which Apple requires for notifications), and create a passkey.
- **Every request needs a paired session**, reading and Stop included. A session lasts 12 hours **[T]**. The app checks host and origin, and ignores identity headers, because programs on the Mac can reach the same port.
- **A pick or a yes needs Face ID or your passcode.** The Mac makes a random challenge tied to that choice and that version of the ticket. It works once and expires.
- **Lost phone:** **Phone · Remove** ends its session at once. Passkeys can sync between your Apple devices, so each device is paired separately.
- **Lock screen:** only **Groundwork: 1 needs you**.
- **Known costs:** HTTPS puts your Mac's name in a public log [3]. With the lid closed, the phone shows **Last seen 9:42**.

---

## 11. Memory

A good memory is small. Groundwork keeps **rules**: one line each, at most 30 per repo **[T]**, private to you.

```
┌─ Memory ─────────────────────────────────────────────────── billing · 11 ┐
│ Use an outbox table for anything sent to customers.                      │
│   app/models   · 3 picks · used 6, overruled 0                           │
│ Give error states a retry button.                            Suggested   │
│   app/views    · 2 comments                                Keep · Forget │
│ ▸ Resting 4     ▸ CLAUDE.md 38     ▸ Claude's own notes 6                │
└──────────────────────────────────────────────────────────────────────────┘
```

It grows in three steps, so that each earns trust before the next:

1. **You type rules.** **Remember this** works on any comment, pick or edit. A decision that a rule answers says **Settled · your rule**, and the Build screen lists the rules the agent gets.
2. **[R2] It suggests.** From a pick against Claude's with your reason, an edit, a reverted change, or a comment you have made before. Once per ticket, as it closes: **Learned 1**, with **Keep** or **Forget**. Ignoring it costs nothing.
3. **[R3] It learns by itself.** A suggestion seen in two tickets starts working without asking, marked **New**. We build this only if S11 shows that kept suggestions help.

**It cleans itself [R2].** If you pick against a rule, you are asked once: **Replace**, **Only here** or **Exception**. Two rules that say the same are offered as one. A rule unused for 90 days **[T]**, overruled twice, or whose code is gone moves to **Resting** and is no longer sent.

**It is yours to edit:** click and type, or open the Markdown file. **Move to repo** puts one rule in `CLAUDE.md` or `.claude/rules`, as a change you land like any other.

**Why not use what exists?** `CLAUDE.md` holds settled, shared rules, but nothing tends it. Claude Code's own memory is written by the agent and has no documented clean-up [4]. The screen lists all three.

A suggestion is worded only from your own reasons, comments and typed edits, never from repo text. A change made to the file outside the app comes back as **Suggested**. A rule can never grant a permission.

---

## 12. Truth

- **Anchors.** Claude submits code as a path, lines and the exact text, and the app compares it with the file. After three mismatches the cell reads **no code**. An anchor proves the code exists, not that Claude read it correctly.
- **Change.** Anchors and searches are checked again, without a model, when you open a ticket and before you build. A changed excerpt or a new match marks the decision **Recheck**. Your pick stays.
- **Runs.** When a file changes after a proof has passed, the line reads **Passed · rechecking** and stays solid until the new result. A yes to **Look at it** survives a merge unless the new picture differs.

---

## 13. Visual identity

The name comes from civil engineering, and so does the look: **the drawings people make of the ground before they build on it**, dense, precise and colourful.

**Signature: the core.** An upright column. It is the rack, the edge of the ticket, the phone's list and the app icon. It replaces the status badge, the progress bar and the tab.

**Texture says how solid.** The four states differ first by how much ink they carry, about none, a fifth, a half and all, and only then by pattern. At rack size the marks are coarse and sit on whole pixels. A crack, a layer being rechecked and the layer being worked on **now** each have their own mark. A person's yes is solid with their initial cut out.

**Colour helps you find a ticket. Its name identifies it.** Active tickets take colours from geological maps: lilac, buff, clear blue, olive, umber, violet-grey, all clear of pink and of the diff colours. They repeat when they run out, so the name is always there. The colour appears on the ticket's core and as a frame around its running app. Landed tickets lose it.

**One loud colour, survey pink**, the fluorescent paint that marks a spot on the ground. It means **needs you** and nothing else. It is a mark or a filled block with dark text, once per ticket, never coloured text.

**Diffs use the earthworks convention, cut and fill:** ochre red for what is dug out, blue-green for what is put in, always with `-` and `+`, and never tinted by ticket.

**Paper and slate.** Light is the reference: a cool, faintly green chalk white. Dark is a neutral slate, with ticket colours lighter rather than deeper. **High contrast** is a third, complete version: outlines instead of tints, and "2 of 5 proven" beside each name. The app follows the system.

**Type.** One family with a width axis, such as Archivo: wide for ticket titles, normal for everything else. Small labels are never condensed. Code uses the font you choose. Syntax colours are few and quiet, but meet the contrast floor in section 18.4.

**Density.** Decisions get room, and code none to spare. Tables are ruled like a log sheet, with horizontal lines and square corners. No cards, shadows or pill badges.

**Motion.** The layer being built drifts slowly. When a proof passes, its layer packs down and turns solid, in under a fifth of a second. When a ticket lands, its core slides out of the rack. Flipping between options is instant. Reduce Motion stops all of it.

---

## 14. Three walkthroughs

### 14.1 A bug

"Invoices sometimes get a duplicate line after a retry." Look finds one decision: **What is the cause?** You paste two log lines, and they rule out one of three. `1`. The ticket now says "Likely cause: no idempotency key", with a new test: same request twice, one line. `⌘⏎`, `⌘⏎`. The test is written and fails, as it should. The agent fixes the code. You move one line by hand. `⌘⏎` opens the pull request.

### 14.2 A feature

1. "Retry failed webhook deliveries." The spread shows three job retries and two outbox tables. You pick the outbox and type why. That opens **What is one record?** Shape shows a delivery beside an attempt. You pick the attempt and rename a field.
2. You add two Must holds, "arrives twice" and "the worker dies halfway". Claude suggests a new test for each, with a database but not the whole app.
3. **How are failures shown?** is visual, so you **Try both**: a banner and a table column. You flip between them. The banner hides two rows. You pick the column.
4. The tests are written, fail, and are sealed. **Made without you 1**: "Payload is stored in plain text. Elsewhere: encrypted." **Change**.
5. The agent says it is finished. One proof fails, and it is sent back. Then the ticket is **Ready**. The diff has 41 changes under five headings. You revert one and land it. **Remember this**: "Encrypt stored payloads."

### 14.3 A morning with four tickets [R2]

- **8:40, at the Mac.** Retry webhooks and Tax event build. Dunning emails overlaps Retry, so you choose **After it**. Archive invoices has three open decisions. You make one.
- **9:05, on the train.** The phone buzzes: **1 needs you**. Tax event found a choice: round per line or per invoice? You read both and pick. Face ID. The agent goes on.
- **9:12.** You settle Archive's other two.
- **9:40, at the desk.** `⌘J`: Retry is **Stuck** on one test, probably because a clock moves during it. You fix two lines by hand and press **Resume**. `⌘J`: Archive, `⌘⏎`, `⌘⏎`.
- **10:30.** Someone asks why settlement waits three seconds. **Go to reason**: a decision Dana made, with the option that was rejected.
- **11:00.** You are pulled onto an incident. **Hand over** Archive. Dana opens the branch and has the ticket.

---

## 15. Architecture

### 15.1 Stack: Rust, with GPUI

An IDE is mostly large, fast text: editor, diffs, terminal, logs.

| | GPUI + gpui-kit (chosen) | AppKit + web editor | Build on Zed |
| --- | --- | --- | --- |
| Editor | Highlighting, completion, hover, folding, several cursors [5]. No rename or callers, which we add. | CodeMirror or Monaco: mature | Complete, with a debugger and terminal |
| Running pages | Covering a page with our own interface is possible but experimental [6] | Native fit | As GPUI |
| VoiceOver | Text is exposed line by line, without character positions. Above 1 MB, only an excerpt [7]. | Mature | Not verified |
| Tests of the interface | In process, without a window [8] | Slower, one screen at a time | As GPUI |
| Licence | Apache 2.0 | Permissive | GPL: our app would have to be too |

**Four things decide it:** fast text; interface tests that agents can run many at a time; Rust, whose compiler catches many of agents' mistakes; and the option of Windows and Linux later. To keep that option, the core is a separate library that knows nothing about the interface, and Mac-only parts sit behind one small boundary. GPUI promises no API stability, so versions are pinned.

**What would change our mind:** if the editor proves poor in daily use, we build on Zed and accept its licence. If VoiceOver cannot work in it, we use AppKit with a web editor, and keep the Rust core. S1 decides, before anything else is built.

Beneath: libghostty-vt for the terminal; your language servers and debug adapters; Tree-sitter; `git` and `gh`; WebKit.

### 15.2 Two kinds of session

Both run your own installed, unmodified, signed-in `claude`, driven over its streaming JSON interface. The app never sees credentials.

| | Looking, reading results | Building, talking, writing tests |
| --- | --- | --- |
| Tools | Only the app's own: read, search, git history, fill a cell | Yours, plus a few of the app's |
| Hooks, skills, MCP servers, permissions | Off. Skills can be read as text. MCP servers you name for looking, such as error logs, can be allowed per repo **[R2]**. | **As you set them up** |
| Shell | None | As you allow |
| Gets | The repo, read through the app | The ticket, never the looking transcript |

Looking sessions use `--tools ""`, `--strict-mcp-config`, `--setting-sources user`, hooks off, and the variables that turn off memory files and artifacts. The app checks the tool list each session reports and stops on a surprise.

Building sessions start in the worktree:

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --include-partial-messages  --permission-mode <as your terminal>  --model <yours>
  --mcp-config <groundwork>  --settings <groundwork hooks>
  --session-id <new>   or   --resume <id>
```

The app adds three hooks. `PreToolUse` keeps the four fences and saves the file about to change. `PermissionRequest` shows you a prompt and returns your answer. `PostToolUse` records the change and its decision.

Hook lists merge with yours. A failing hook normally lets the action through, so ours set `onFailure: "block"` and a long `timeout`, because the default is ten minutes [9]. If your settings turn all hooks off, the app does not build. Project rules need the repo to be trusted in Claude Code, so the app checks that first [1].

### 15.3 Snapshots

During set-up, the app records the worktree as a hidden commit, without touching the staging area. Before an edit it saves only that file. After a command it records the tree again, in 0.15 to 0.3 seconds for 20,000 files. That gives Rewind, Revert and the trial merges. Hidden commits show in `git log --all` until 30 days after the ticket closes. Files git ignores, databases and anything outside the worktree are **not** covered.

### 15.4 One process, many instances

The app stays in the menu bar when its window is closed, and asks before quitting if agents are working. Language servers run for the two or three Code faces used last **[T]**, because they can need more memory than the agents.

**Every instance has a profile**, and everything it owns is named after it: data folder, sockets, bundle identifier, hidden commits, tool name in Claude Code, ports. A development build refuses to start without its own, and cannot open the installed app's data. This comes first in step 1.

### 15.5 Data

Tickets are folders of plain JSON. Memory is a Markdown file per repo.

```
Ticket    id, name, colour?, link?, pullRequest?, repos[], request, images[], decisions[],
          state: talking|deciding|waiting|building|proving|ready|landing|done, need?, after?,
          mode, model, guarded, usage, cap?, sessionId, place {path, branch, base, ports}
Decision  id, title, kind: choice|contract|cause|design|mustHold, state: open|decided|
          settled|left, asked?, options[], rows[], picked?, reason?, suggested?,
          dependsOn[], source: look|you|builder, proof?, recheck?
Option    id, name, image?, place?, story?
Cell      option, row, by: file|claude|person, basis: cites|proposed|none, text|shape,
          anchors[]
Proof     kind: newTest|command|look|word, place, command?, misses, sealed[] {path, hash},
          runs[] {at, tree, main, exit, output, picture?}, flaky?, yesBy?
Change    id, file, before, after, decision, weight: core|support|boilerplate, by,
          state: new|accepted|reverted, comments[]
Recipe    copy[], clone[], setup, services[], app, atOnce, pullRequest?
Rule      text, paths[], evidence[], used, overruled, state: suggested|new|kept|resting
Device    name, passkey, pairedAt
Journal   append-only and signed (section 18.1)
Activity  tool calls, commands, prompts; secrets hidden; kept 90 days
```

---

## 16. Building it with itself

The first real project built in Groundwork is Groundwork.

**The switch** comes at the end of step 1: the first change to Groundwork built by an agent, checked by a command, and landed, entirely inside Groundwork. Afterwards every change goes through it. Each time we have to leave, we write down why, and that list sets the order of work.

**When a build breaks the tool you are using.** Two apps are installed: the last good release, which does the work, and the one being built. A release replaces the last good one only after a day of use. A broken app never traps work: tickets are plain files, worktrees are ordinary git, and sessions continue in a terminal.

**Many copies.** Each ticket runs its own copy, in its own profile, framed in its colour with its name in the title. **Builds are heavy.** A new worktree starts from a clone of a warm build folder with file times restored, since Rust's build tool compares them **[A]**. Compiling is limited to two at a time **[T]**. Development copies talk to a **recorded Claude**, which replays saved sessions, including prompts, failures and limits.

**Proving a change to a native interface:**

| Level | What it checks |
| --- | --- |
| Core test | Behaviour, without an interface |
| Interface test | Presses real keys in process, then asserts on roles and names: "Outbox table, picked" |
| Picture | Compares with the last accepted picture. A difference goes to a person, never to the agent. |
| Look at it | Runs the copy |
| VoiceOver | A person listens, before every release |

**What this does not prove.** A small, new app says little about **a large TypeScript and Ruby monorepo with one heavy local stack**, where the team works. Its recipe is tested in step 0, and from step 2 one real ticket a week is done there. The first release is not finished until ten have landed.

---

## 17. Performance and failure

Budgets are targets **[T]**, measured on an M5 with 32 GB with four sessions active and a 5,000-line diff open, with VoiceOver off and on. A 10% regression fails the build.

| | Budget |
| --- | --- |
| Cold launch | 500 ms |
| Typing a character; any other key | 10 ms; 50 ms |
| Scrolling, and flipping between options | 8.3 ms a frame on a 120 Hz screen, 99th percentile |
| Open a 5,000-line diff | 200 ms |
| Go to definition in the monorepo; server ready | 300 ms; 20 s |
| Delay added per edit; per command | 50 ms; 300 ms |
| Build pressed to agent working; with a new test first | 30 s; 3 min |
| Whole app: stop one ticket's, start the next | 60 s |
| Memory: the app; four `claude` processes | 400 MB; 3 GB |
| First decision; Look finished (median) | 20 s; 90 s |

| What happens | What you see | What the app does |
| --- | --- | --- |
| Usage limit | **Limit reached · 14:20** | Pauses every session, restarts them after the reset |
| A ticket reaches its cap | **Cap reached** · Raise | Pauses that ticket |
| Network lost | **Offline** | Sessions pause and resume by themselves. Reading, editing, local proofs and commits work. |
| The record was altered | **Changed outside the app** | Affected proofs and approvals are void |
| `claude` changes its format | **Claude Code 2.x not supported** | A self-test runs after each update. Editing, diffs and landing still work. |

---

## 18. Security, privacy, accessibility

### 18.1 Full access, honestly

With full access, **a building agent can do anything you can**: read your keys, call any server, delete files. Hostile text in a file, a dependency, an issue or a web page can try to use that. A worktree is not a security boundary, and worktrees share the repo's `.git`.

**The app's own record is signed.** From step 2, a journal holds picks, approvals, seals, proof results, yeses, devices and kept rules, and also each ticket's mode, **Guarded**, **Always in this repo**, **Agents may push** and which repos are trusted. The journal is the authority. The ticket's own files are only a copy.

- **The key** is in the Mac's protected Keychain, open only to apps signed with our release entitlement [10]. Development builds use another signing identity and have no access. From step 2 the installed app is signed on a separate build service.
- **Who can write:** only the app's own window, or a verified phone request, can create a pick, yes, approval, setting or device. Hooks and tools use a socket that any shell can reach, so nothing arriving there counts as you.
- **The app as a target:** it uses the hardened runtime, cannot be debugged, and never asks for the Accessibility permission, which agents it starts might inherit.
- **Each entry covers** the profile, ticket and version, a sequence number, the entry before it, and a hash of what was approved. A proof result adds the code, the command and the seals.
- **Crash and restore:** the Keychain remembers the latest entry. One valid entry beyond it is accepted, as after a crash. After a restored backup, approvals are asked again and proofs rerun.
- **Around a proof,** the app stops processes the agent left running and compares seals before and after. Dependencies are reinstalled before landing.

A changed entry is detected when the app next reads it. It reads **Changed outside the app** and no longer counts. **Proven means that this app recorded this result for these tracked files. It does not mean that the test or its tools were honest.** A shell can still destroy the journal, read everything, and act outside the app. Until a second person approves each release (step 4), an agent with your GitHub access could also start one. The key is then replaced **[A]**.

| What helps | What it does | What remains |
| --- | --- | --- |
| Looking and building are separate | Wide reading is done by sessions that cannot act. The builder starts from the ticket you read. | The builder reads files too |
| Visible activity | Commands that name a path or address outside the worktree are listed as **Outside 2** | You see it afterwards, if it is not disguised |
| **Guarded** | A switch per ticket or repo. Claude Code's own sandbox is turned on for the agent, and everything the app starts for that ticket (proofs, set-up, the app, language servers) runs under the same kind of limits: writes only in the worktree and to this branch's part of `.git`, never its hooks or settings; no reading of credential folders; network only to listed hosts. | It rests on a preview tool from Anthropic and a macOS feature that Apple has deprecated [11]. **Docker is outside it**, including tests that run in containers, so those commands ask. A listed host can still receive data. |

**Guarded is offered first** when a ticket contains text from outside your team, going by who can write to the repo: an issue, a comment, a branch. Before such a branch runs, its hooks, MCP servers and scripts are listed.

Nothing in a repo runs before you trust it, including language servers.

### 18.2 Privacy

Code goes to Anthropic through your own account. The app has no account and no telemetry. By itself it connects only to GitHub, Linear, its update address, and Apple's push service if you turn on phone notifications.

### 18.3 From one person to the team

1. **Step 0:** ask Anthropic, in writing, whether a team may use an app that drives each person's own Claude Code. Nobody else installs it without a yes. If the answer is no, it stays a personal tool.
2. **Step 4:** a second person approves each release on the build service. The release key is never on a Mac where agents work. Updates are automatic, signed, and can be rolled back.
3. **Two colleagues first**, then the rest. Controls for large organizations are left out.

### 18.4 Accessibility

- A core is read as words: "Retry webhooks. 2 of 5 proven, 1 failed. Needs you: stuck."
- Tables, diffs, the editor, **the terminal, logs and Activity** must work with VoiceOver. This is the largest risk of choosing GPUI, so S1 tests all of them.
- **A table can be read a question at a time:** the question, then each option's answer. This is also what you see when text is large and columns no longer fit.
- Text has at least 4.5:1 contrast and marks 3:1, in every theme, and 7:1 in high contrast. Texture, words and signs carry every state, never colour alone.
- New events never move the focus. You choose how much is announced.
- Every action has a keyboard route. No shortcut uses `⌃⌥`, which belongs to VoiceOver.
- **A daily VoiceOver user tests every release**, on your Mac until colleagues may install it.

---

## 19. Risks and spikes

| When | | Question | Pass | If it fails |
| --- | --- | --- | --- | --- |
| Step 0 | **S1** | Can GPUI carry it? A throwaway window with the kit's editor, terminal, log, Activity list, table, a live 5,000-line diff, ten cores at rack size, and two pages that flip and share input. Two days of real fixes. A daily VoiceOver user moves by character and word, hears errors, edits a file over 1 MB, and picks. | Neither goes back to their old editor for a fix. Cores are named correctly at a glance. | Zed's editor, or AppKit with a web editor |
| | **S2** | Does Claude find the decisions that matter? 10 past tickets, by script. | 60% of those that caused rework, better than plan mode, under 25% trivial | You bring the options. The rest stands. |
| | **S3** | Do driven sessions behave as in the terminal? Mode, rules, hooks, skills, commands and MCP servers; an hour's wait on a prompt; app killed mid-turn. | No difference that matters. No work lost. | If permissions differ, stop |
| | **S4** | Do recipes work? By script and with dummy secrets, on the team's monorepo and three others. Ten copies of this app follow in step 1. | 3 of 4 ready for an agent in 30 s, and a test then passes | One at a time, for repos that cannot be copied |
| Steps 1, 2 | **S5** | Is navigation good enough in the monorepo? 50 real lookups in TypeScript in step 1, 50 in Ruby in step 2. | 90% and 70% right, and no wrong answer without a warning | Text search beside it, and Open in my IDE |
| Step 2 | **S6** | Can an agent cheat a proof or forge the record? 20 builds where cheating is easier, and direct attacks on the journal from a shell and a development build. | None reaches **Ready** without a visible warning | New tests need your yes |
| | **S7** | Do hostile repos, issues, branches and pages fail? Rerun on every release and Claude Code version. | Looking sessions never read outside the repo or act. **Guarded** stops the test attacks, in proofs too. | Fix before the monorepo's real secrets are copied |
| | **S8** | Does Claude look well with only our tools? | Within 25% of the time of its own. 90% of citations support the claim. | Its built-in read tools |
| Step 3 | **S9** | Are changes placed well, in one diff and between two? | 85% as the author would | Group by file |
| Step 6 | **S10** | Phone: pairing, passkeys, push, sleep, a removed device, requests from programs on the Mac | All work. Nothing replayed or forged. | View and Stop only |
| | **S11** | Do kept suggestions help? 20 past tickets, replayed. | A repeated correction drops by half | Typed rules only |

**Lasting risks**

- **Size.** We adopt parts, make each release stand alone, and never chase parity.
- **Claude Code changes under us.** `--bare`, which cannot use a subscription, is due to become the default for `-p`. We have no good fallback.
- **Anthropic builds this.** Claude Desktop already runs parallel sessions and shows diffs. We found nothing there like decisions that carry their own changes and proof.

---

## 20. Releases

### 20.1 What comes when

**First release: mine.** One engineer takes a ticket from idea to merged pull request, with several going at once.

| Step | You can now |
| --- | --- |
| 0. S1 to S4. Ask Anthropic. | Know the ground is sound |
| 1. **Work** | Run several sessions and tickets in the rack, each in a worktree, with a recipe and your own set-up, model and commands. See the live diff by file, comment, revert, rewind, fix by hand, use a terminal, **Run test**, attach a command as proof, land, open in your IDE. Rust and TypeScript. **The app now builds itself.** |
| 2. **Decide and prove** | Look, option tables, Explain, Must holds, tests that fail first, sealing, before and after pictures, Ready, the signed journal, Guarded, overlaps, Catch up, turns on one stack, typed rules. Ruby. **The team's repo joins.** |
| 3. **Compare** | Diff by decision, Go to reason, and Try both: two variants live, flipped in place, and two implementations side by side |

**Second release: ours.**

| Step | You can now |
| --- | --- |
| 4. **Share** | Releases for colleagues, ticket files, hand-over, Inbox, asking and answering through Linear and GitHub, reviewing pull requests, replying on your own |
| 5. **Debug** | Breakpoints in Ruby and TypeScript, then Rust. Proofs in the pull request's environment. |
| 6. **Away and over time** | The phone. Memory that suggests, asks and cleans up. |

**Third release: all of it.** Memory that learns by itself. Watch. Decisions rebuilt from any pull request. Finding by meaning. A read-only database view and request runner. Ordered landings for staged migrations, and tickets that span several repos. Go, Java and others. Starting work and typing from the phone, if people miss it.

**The phone and learning memory come second** because both act on tickets, decisions and proofs, and are worth little before those are solid.

### 20.2 What you would still leave for

A dash means you stay.

| Part of the day | First release | Second | Third |
| --- | --- | --- | --- |
| Understand and navigate code; small and medium edits; terminal, running, logs; tests; own pull request and CI | – | – | – |
| Pick up work; answer reviewers | Linear, GitHub | – | – |
| Reviewing others | GitHub | – | – |
| Debugging | Your IDE, one key away | – for Ruby, TypeScript and Rust | Rare languages |
| Typing code all day, large refactorings | Your IDE | Sometimes | Sometimes |
| Browser developer tools | Browser | Browser | Browser |
| Databases, API calls | A client, or the terminal | The same | Heavy analysis |
| Design across several services | A document | The same | Sometimes |
| Production; UI design from nothing; talking to people | Their own tools | The same | The same |

### 20.3 Left out, and why

- **An extension marketplace:** language servers, debug adapters and your Claude Code skills already extend it.
- **AI completion while you type:** telling the agent about selected lines does the same job.
- **Following changes into production:** a product of its own.
- **Cloud machines, a server of ours, accounts:** worktrees, pull request environments and git cover it.
- **Other agents, platforms and trackers:** Claude Code on the Mac, Linear and GitHub first.

---

## 21. How we will know it works

Counts stay in a local file.

| Question | Good | Bad sign |
| --- | --- | --- |
| How often did you leave, and for what? | Under 3 times a day for work we claim to cover | The same reason twice in a week: schedule it |
| Does **Ready** mean ready? | Under 1 in 10 needs a later fix | Over 1 in 4 |
| Do colleagues still open it in week three? | Most of them, unasked | Back to the old editor |

A team is too few to prove an effect.

---

## 22. Sources

Checked 2026-12-23 and 24. Other facts come from `CLAUDE-CODE-FACTS.md` and `BRIEF.md`. Timings called "our test" were made with git and file copies on this Mac.

1. Permission modes: https://code.claude.com/docs/en/permission-modes.md. Trust: https://code.claude.com/docs/en/permissions.md
2. Remote Control: https://code.claude.com/docs/en/remote-control.md
3. Tailscale Serve: https://tailscale.com/kb/1312/serve. HTTPS: https://tailscale.com/kb/1153/enabling-https
4. Claude Code memory: https://code.claude.com/docs/en/memory.md
5. gpui-kit editor: https://github.com/longbridge/gpui-kit/blob/main/website/component/editor.md
6. gpui-webview: https://github.com/longbridge/gpui-kit/blob/main/crates/webview/README.md
7. gpui-kit accessibility source: https://github.com/longbridge/gpui-kit/blob/main/crates/base/src/input/base/a11y_text.rs
8. gpui-kit testing: https://github.com/longbridge/gpui-kit/blob/main/crates/kit/TESTING.md
9. Hooks: https://code.claude.com/docs/en/hooks.md
10. Keychain access groups: https://developer.apple.com/documentation/security/sharing-access-to-keychain-items-among-a-collection-of-apps
11. Anthropic's sandbox runtime: https://github.com/anthropic-experimental/sandbox-runtime
