# Groundwork: product and engineering plan, v11

*Working name, no trademark search done.* **[A]** is an unverified assumption, **[T]** a target. **[R2]** and **[R3]** mark the second and third release. Numbers in brackets are sources (section 15). Example content is invented.

## 1. The idea

An IDE where agents do most of the typing. You run several tickets at once, and each one starts by agreeing **what must be true when it is done**. The app checks that list itself, so "done" is never just an agent's word.

```
  Shape the idea  →  Agree "Done when"  →  Agent works  →  See the proof  →  You review  →  Merged
```

1. **One home.** Everything that needs you is on one screen.
2. **Done is checked, not claimed.** The app runs the checks.
3. **Agents work in their own copy.** Your files change only when you change them.
4. **Everything can be undone** in the code.
5. **Show the thing,** not a description of it: the design, the diff, the output.

A one-line fix needs none of this. Open the file, change it, commit.

## 2. Overview

```
┌───────────────┬──────────────────────────────────────────────────────────┐
│ billing       │ ┌─────────────────────┐ ┌─────────────────────┐ ┌───────┐ │
│               │ │ Archive invoices  ● │ │ Round tax         ● │ │ Retry │ │
│ Overview      │ │ ┌───────┐ ┌───────┐ │ │ Per line, or per    │ │ webho…│ │
│ My files      │ │ │design │ │design │ │ │ invoice?            │ │ $ rspec │
│               │ │ │   1   │ │   2   │ │ │ [Line] [Invoice]    │ │ 12 ok │ │
│ Tickets       │ │ └───────┘ └───────┘ │ │                     │ │ 1 fail│ │
│ ◔ Archive   ● │ └─────────────────────┘ └─────────────────────┘ └───────┘ │
│ ◑ Round tax ● │ ┌─────────────────────┐ ┌─────────────────────┐           │
│ ◕ Retry       │ │ Dunning emails      │ │ Export dates      ✓ │           │
│ ○ Dunning     │ │ Editing mailer.rb   │ │ 3 of 3 · 4 files    │           │
│ ● Export      │ └─────────────────────┘ └─────────────────────┘           │
│               │            ( 2 need you · Next ⏎ )                        │
└───────────────┴──────────────────────────────────────────────────────────┘
```

- **A card shows the most useful thing right now:** designs to choose between, a question with its answers, live output, or the finished result. You can answer on the card.
- **You can steer from here.** Every working card has a message field and a stop button. **Side by side** in a ticket's toolbar puts a second agent next to it.
- **Cards that need you come first,** marked in pink. `⏎` opens the next one. `⌘J` does the same from anywhere.
- **The ring** has one segment per line of Done when. Green is proven, red has failed, hollow is still to come.
- **Catch up** answers "what happened while I was away?" It has three columns: what finished, with a picture of each result; what agents decided without you, with **Keep** and **Change**; and what needs you. A bar offers it when you return after 20 minutes **[T]**.
- **The status bar** shows how much of your Claude limit is left and when it resets **[A]**, and how many agents have full access. Click to change one agent's access. Claude Code reports the reset time [8]. Whether it reports the share used is not verified. If not, the bar shows only warnings.
- **My files** is your own checkout, for reading, quick edits and git.
- Nothing jumps while you type. If you are in another app, you get one notification.

**New** (`⌘N`) is one small sheet:

```
┌──────────────────────────────────────────┐
│ Retry failed webhook deliveries          │
│                                          │
│ Done when                                │
│   A repeated event is delivered once     │
│   +                                      │
│                        Build   Shape it ⏎│
└──────────────────────────────────────────┘
```

Type, paste a Linear or GitHub link, or drop a picture. **Build** starts at once. **Shape it** works the idea out first (section 3.1). Done when can stay empty, and Claude then suggests lines. **Open session** brings one in from your terminal, copying its loose changes and leaving your checkout alone. **[R2]** Assigned issues and review requests appear as cards.

## 3. A ticket

```
┌────────────────────────────────────────────────────┬─────────────────────┐
│ Retry failed webhooks      Agent  Changes  Code  Run│ Done when           │
├────────────────────────────────────────────────────┤ ✓ Repeated event is │
│ Read 41 files                                       │   delivered once    │
│                                                     │   Test · 14:02      │
│ ┌─────────────────────────────────────────────────┐ │ ◌ Nothing is lost   │
│ │ Where should retries live?                      │ │   if a worker dies  │
│ │ 1 Job queue      Nothing to build               │ │   Test · running    │
│ │                  Lost if Redis restarts         │ │ ○ Failures are      │
│ │                  Used in 3 places  email_job.rb │ │   visible           │
│ │ 2 Outbox table   Can be queried                 │ │   You look          │
│ │                  One more table                 │ │ + Add               │
│ │                  Used in 2 places  ledger.rb    │ │                     │
│ └─────────────────────────────────────────────────┘ │ Decided             │
│ You chose Outbox table                              │   Outbox table      │
│ Editing webhook_outbox.rb                           │ By Claude 2         │
├────────────────────────────────────────────────────┤   Batches of 100    │
│ Message                                             │   Gives up at 24 h  │
└────────────────────────────────────────────────────┴─────────────────────┘
```

**In the middle, the agent:** its live transcript, questions asked inline, and a message field. Messages arrive after the current step. Your skills and slash commands work here **[A]**. `⌘.` stops it. **Rewind** on any step puts the code back to that point.

**On the right, Done when:** the agreed list, each line ticked by its check. Below it are the decisions, yours and Claude's.

### 3.1 Shaping an idea

Most of the work is deciding what to build, so a vague sentence is a fine start. It happens in the ticket itself, with nothing new to learn:

```
┌────────────────────────────────────────────────────┬─────────────────────┐
│ Customers should be able to pause their subscription│ Done when           │
│                                                     │ ○ Back on the date  │
│ Two things can already be paused                    │   they pick         │
│ ┌ trial.rb ─── 4 uses ┐ ┌ payout.rb ─── 1 use ┐     │ ○ Shown on the      │
│ └─────────────────────┘ └─────────────────────┘     │   account page      │
│ Three ways it could work                            │ + Add               │
│ ┌ Pause button ┐ ┌ Pick a date ┐ ┌ At cancel ┐      │                     │
│ │   [sketch]   │ │  [sketch]   │ │ [sketch]  │      │                     │
│ └──────────────┘ └─────────────┘ └───────────┘      │ Build               │
└────────────────────────────────────────────────────┴─────────────────────┘
```

1. **What you already have:** real excerpts, side by side.
2. **Two or three directions,** as rough sketches for a screen, or fields and steps for a system. Sketches are drawings, made in seconds, not builds.
3. **Only the questions that matter** (section 3.2). Each answer fills in Done when.

**Build** is available from the first line of Done when. Shaping sessions can read but not act.

### 3.2 Questions

- The agent asks only when two answers are reasonable in this repo and you would notice the difference. If the repo or a rule of yours settles it, the answer is listed under **Decided**, with its source.
- An answer shows what it is good and bad at, and where the repo already does it. **Used in 3 places** opens those excerpts side by side, read from your files.
- For stored data or an API, the answer shows the proposed fields as code, which you can edit.
- A claim with a file beside it was checked against that file. A claim without one says **No source**.
- `1` to `3` answers. Type instead to ask something back. **Suggest** shows Claude's preference, which is otherwise hidden so that you think first. **Ask someone** copies the question for Slack. **[R2]** It can post to the issue, and the reply comes back here.
- A small choice that is easy to undo is made without you and listed under **By Claude**, with **Change**.

### 3.3 Choosing a design

Two agents build two versions, in separate copies. The page fills the window. One control floats over it.

```
┌──────────────────────────────────────────────────────────────────────────┐
│                                                                          │
│                      [ the running page, edge to edge ]                  │
│                                                                          │
│        ( 1  2  +  |  Hold to compare  |  Many rows ▾  |  Pick )          │
└──────────────────────────────────────────────────────────────────────────┘
```

- **Hold to compare** (or hold `⌥⌘`) shows the other version in the same place, and releasing returns. A tap switches and stays. With three, "the other" is the one you saw last. Typing and clicks go to both **[A]**.
- **States:** empty, many rows, loading, failed, narrow, dark, large text, keyboard only.
- **Differences** lists them in words, such as "Row 48 → 36 px" or a new focus order. It is also how the choice works without sight.
- Component stories are used where the repo has them, written by each agent. Two can then be live even if the whole app runs only once.

The same command, **Compare**, works for code. The two versions appear side by side in Changes, one row per job the code does, with the real difference first.

### 3.4 Changes

```
┌ Changes 41 ──────────────────────────────────┬───────────────────────────┐
│ ▾ Look closely                               │ webhook_outbox.rb         │
│     spec/webhook_spec.rb    test weakened    │  12   scope :due, -> {    │
│ ▾ Repeated event is delivered once           │  13 -   where(sent: nil)  │
│     webhook_outbox.rb                        │  13 +   where(sent: nil,  │
│     deliver.rb                               │  14 +     failed: nil)    │
│ ▾ By Claude                                  │      ┌──────────────────┐ │
│ ▸ Routine                4 files             │      │ Use the index    │ │
├──────────────────────────────────────────────┴───────────────────────────┤
│ Discard            Send back 1                      Open pull request    │
└──────────────────────────────────────────────────────────────────────────┘
```

- **Grouped by reason.** First what deserves suspicion: weakened tests, and files that make code run, such as hooks, scripts and CI. Then one group per decision or line of Done when. **Routine** is Claude's judgement and sits last.
- **Nothing goes missing.** The app counts every change and places each once. Leftovers are listed first.
- Comments collect and go with **Send back**. Any single change can be reverted, and the right-hand side can be edited. Interface changes show before and after pictures.
- **Open pull request** updates the branch from main, runs all checks again, then opens it. If something is unproven the button reads **Open anyway**, and the pull request says so. Its text lists the decisions, reasons and checks. CI results return to the ticket. A repo can be set to merge directly.

### 3.5 Until it is merged

The card stays after the pull request opens and shows three steps: **CI, Review, Merge**. A failed check goes back to the agent with its log. A conflict or **[R2]** a reviewer's comment becomes a question on the card: **Fix it** or **Reply**. When everything passes, the button reads **Merge**.

### 3.6 Pointing at the running app

In **Run**, click any part of your app. It is outlined and named, and you say what to change: "quieter", "line these up". A few common changes are buttons and show at once in the page. The agent then makes them in the code, using your design tokens.

The app finds the component from the framework's own development data. That is realistic for React **[A]**. For server-rendered pages it sends the element, its classes and the template that was rendered, which is less exact. S12 tests both.

### 3.7 Code and Run

| | What it is | What it adds |
| --- | --- | --- |
| **Code** | An editor for reading and fixing: completion, errors, rename, definition, callers, from language servers | **Why?** on a line shows the decision behind it, or the commit. `⌘O` opens the same line in your other IDE. |
| **Run** | The ticket's app, its log, and a real terminal in its copy | New errors since this ticket are marked. Any command can be sent to the agent or added to Done when. |
| **Debugger** [R2] | Breakpoints and variables, for Ruby and TypeScript, then Rust | **[R3]** Step through a check and see where events part from what was expected |

**Explain** works on any selection, in plain words about this repo. `⌘P` finds files, names and text. `⌘K` holds every other action. `⌘1` to `⌘4` switch tabs. Callers in Ruby are incomplete, and the list says so.

## 4. Done when

The agent asks its questions, then proposes each line with a check. The list and its exact commands appear in the transcript with one button, **Build**. That is your approval, and you give it once.

| Check | Ticked when |
| --- | --- |
| **New test** | It fails before the build and passes after |
| **Command** | It passes. It also runs before the build, so old failures are not blamed on the ticket. |
| **You look** | You approve what the app shows. The tick carries your initial. |
| **No check** | Never. It stays hollow and is counted. |

**Click a tick to see the proof.** A flow is a short recording of the app doing it. A screen is before and after. A test is its failing run beside its passing one. Recordings are made while the check runs, in a hidden browser, and kept with the ticket for 30 days **[T]**. They show what happened once. The check is what decides.

**The app runs them, not the agent:** quick ones whenever the agent pauses, whole-app ones when the quick ones pass and the agent says it has finished, and all of them before the pull request. Failures go back to the agent. After three rounds without progress **[T]** it stops, shows the likely cause and what to try first, and asks for you.

**Against cheating and weak checks:**

- A separate session writes the tests before the builder starts. Then they are locked, and the app compares them before every run.
- A test that gives different results is marked **Flaky** and not ticked. One that was flaky before is shown but does not hold the ticket back.
- A fresh session reads the finished code against the list and looks for special-casing. Its doubts appear in Changes under **Look closely**.
- When code changes after a pass, the line shows that it is being rechecked and stays ticked until the new result.

**Each check runs in the cheapest place that settles it:** the ticket's copy, a few services, the whole app, or **[R2]** the pull request's own environment. If only one whole app fits on the machine, tickets take turns and the card shows the wait.

## 5. Several tickets, one Mac

Each ticket works in its own git worktree, a second folder on its own branch. Its diff is its branch, and discarding it deletes a folder. One **setup** per repo makes a new copy usable:

```
Copy      .env.local, CLAUDE.local.md        Services  postgres, redis   per ticket
Clone     node_modules, vendor/bundle        App       bin/dev           1 at a time
Install   pnpm install --offline             PR        preview environment
```

Claude drafts it, you approve it, and the team can share it. **The number of running apps is set per repo:** one for a heavy stack, ten for a small app.

If two tickets are likely to edit the same file, the second says so before it starts and offers to wait, or to begin from the first one's branch. While they work, git test-merges the branches without touching files, which took 0.05 seconds in our test. A real conflict appears on the card. When main moves, **Update** merges it and repeats the quick checks.

## 6. Agents and permissions

- **They run as you.** The app starts your own installed `claude` with your settings, rules, hooks, skills and MCP servers, and in the permission mode your terminal would use. It has to pass that mode explicitly, because Claude Code's default is stricter when driven by another program [1].
- **A permission request** is a question like any other: the exact command, then **Once**, **Always here**, **Always** or **No**. It waits as long as you do.
- **Four limits keep tickets apart:** an agent's editing tools cannot touch your checkout, another ticket, a locked test or the app's own data. It does not push.
- **Before you press Build,** a separate read-only session explores and asks. It has only the app's own reading tools, so it can read widely and do nothing. The builder gets the agreed ticket, not that session's transcript.
- **Model, effort and a token limit** are set per ticket, with an estimate **[A]**. If your plan's limit is reached, everything pauses and restarts after the reset.

## 7. Memory and glossary

### 7.1 Rules

```
┌ Memory ─────────────────────────────────────┐
│ Use an outbox for anything sent to customers │
│ Error states need a retry button             │
│ Suggested: Never mock the clock   Keep  ✕   │
│ + Add                                        │
└──────────────────────────────────────────────┘
```

A short list of rules, private to you, at most 30 per repo **[T]**. Click to edit.

| Release | It learns by |
| --- | --- |
| First | **Remember** on any comment or answer, or typing a rule |
| **[R2]** | Suggesting a rule when you overrule Claude or repeat a comment. You are asked before an old rule is replaced. Unused rules retire after 90 days **[T]**. |
| **[R3]** | Applying a suggestion seen twice, if S11 shows that suggestions help |

An answer that came from a rule says so. **Share** moves a rule to `CLAUDE.md`, where the team gets it. Suggestions are worded only from what you typed, never from repo text, and no rule can grant a permission.

### 7.2 Project words

```
┌ Memory ─────────────  Rules · Glossary 2 ──┐
│ Settlement                                  │
│   When a customer pays.            (old)    │
│   The bank's daily batch. Not a payout.     │
│   settlement.rb        Keep old   Change    │
│ ─────────────────────────────────────────── │
│ Payout   Money we send to a customer's bank │
└─────────────────────────────────────────────┘
```

Large projects have words that mean something particular, and agents guess at them. As agents read the code they suggest a word, a meaning of at most 140 characters, and the place it comes from.

- **Nothing enters without a person.** A suggestion waits in the glossary and in Catch up, with **Add** or **Skip**. A change to an existing word shows old and new. You can edit the meaning first. Until then, no agent sees it.
- **Agents get it in two ways:** the list of known words at the start, and a tool to look one up. They are not sent the whole glossary. Meanings of words used in a ticket go with the ticket.
- **People get it too.** Known words are underlined in the transcript. Click one for its meaning and source.
- **Find words** builds or refreshes the glossary when you ask. Choose the whole project, a folder, the docs, or only what changed since last time, and see the estimated tokens first. A read-only agent explores in the background, and words appear as it finds them. **Stop** keeps what it has.
- **Review** goes through them one at a time: the word, the meaning, and the code or document it came from. Return adds it, or you edit or skip. There is no "add all". If two places disagree, both meanings are shown and you choose.
- **It starts from what exists.** Definitions already written in the docs come first, then names used often in the code that no document explains. The team's repo has no single glossary, but about 20 of its design documents have a section of terms.
- **It is shared.** Approved words live in `.groundwork/glossary.md` and travel in the pull request of the ticket that found them. Words from Find words get a pull request of their own. Either way a colleague sees them too. Rules stay private.
- **It goes stale visibly.** If the source of a word changes or disappears, the word is suggested again.

A ticket suggests at most three words **[T]**, and Find words at most 40 at a time, most used first. A skipped word does not come back unless its source changes. A meaning is information only. It can never carry an instruction or a permission, and the full text is always shown before you approve it.

## 8. Phone [R2]

```
┌─────────────────┐  ┌─────────────────┐
│ 2 need you      │  │ Round tax       │
│ ┌─────────────┐ │  │ Per line, or    │
│ │ Archive   ● │ │  │ per invoice?    │
│ │ ▭ ▭         │ │  │                 │
│ └─────────────┘ │  │ [ Per line    ] │
│ ┌─────────────┐ │  │ [ Per invoice ] │
│ │ Round tax ● │ │  │                 │
│ └─────────────┘ │  │           Stop  │
└─────────────────┘  └─────────────────┘
```

The same cards. You can read, answer, approve a picture and stop. Typing, permissions, starting and merging wait for the Mac, because an agent with full access turns a sentence into a command.

| | |
| --- | --- |
| **Connection** | A page served by your Mac over your private network (Tailscale) [2]. No server of ours. |
| **Pairing** | Scan a code, add to Home Screen, create a passkey |
| **Each answer** | Face ID or passcode, for that choice only, once. The phone shows the exact words the agent will get. |
| **Every request** | Needs the paired session, even to read. It lasts 12 hours **[T]**. |
| **Lost phone** | Remove it on the Mac, and it is out at once |
| **Lock screen** | "1 needs you", nothing more |

Anthropic's Remote Control works only for interactive terminal sessions and keeps the transcript on its servers while connected [3].

## 9. Team [R2]

One file does it all: `.groundwork/2026-12-retry-webhooks.md` holds the questions, answers, reasons and checks, in plain Markdown.

- **Hand over** commits it with any unfinished work. Your agent stops, and the ticket opens on a colleague's Mac. Checks run again there.
- **Keep decisions** leaves it in the repo after merging, so **Why?** works for everyone. If those lines change later, it says so.
- **Reviewing** a pull request opens it as a ticket, with Changes, Run, comments and approval. **[R3]** Where there is no such file, Claude rebuilds the decisions and says they are its reading.

A file can be written by anyone, so answers from it are shown as coming from the file.

## 10. Look

**A native Mac window,** in the spirit of the system's own apps. Dark is the reference, and light follows the system.

| | |
| --- | --- |
| **Material** | Translucent sidebar, real toolbar, cards that sit above the window, one floating bar. Depth shows what is in front. |
| **Shape** | Rounded, with outer corners larger than inner ones |
| **Type** | The system font, and the system's monospaced font for code. Few sizes. |
| **Colour** | System blue for actions, green for proven, red for failed. **One pink means "needs you"** and nothing else. |
| **Words** | A label, a count, an action. If a picture can say it, no words. |
| **Motion** | Cards settle into place, a ring segment fills, a sheet springs open. Comparing designs is instant. Reduce Motion is respected. |

**For everyone:** every action has a key. Cards, transcript, diffs, editor, terminal and logs work with VoiceOver, and a card reads as "Retry webhooks, 2 of 3 proven, needs you". New events never move the focus. Increase Contrast and large text are supported, and no state relies on colour alone: rings have gaps and symbols. A daily VoiceOver user tests every release.

## 11. Engineering

### 11.1 Stack

**Rust with GPUI,** the GPU interface framework made by Zed, plus gpui-kit for the editor [4]. Window, menus and materials are the system's own; the content is drawn by GPUI **[A]**.

| | GPUI (chosen) | AppKit with a web editor | Building on Zed |
| --- | --- | --- | --- |
| Text, diffs, logs | Fastest | Adequate | Fastest |
| Looks native | Has to be earned | Comes free | Has to be earned |
| VoiceOver | Limited in the editor [5] | Mature | Not verified |
| Windows, Linux later | Yes | A rewrite | Yes |
| Licence | Apache | Permissive | GPL, so ours too |

The core (tickets, git, sessions, checks) is a separate library, so the interface can be replaced. **If GPUI does not look or read like a Mac app in S1, we use AppKit.** Underneath: libghostty for the terminal, language servers, debug adapters, `git`, `gh`, WebKit.

**Languages:** Rust, TypeScript, JavaScript, Ruby, CSS and SCSS first. Then Terraform, YAML, SQL, shell and Python. Then Go, Java and others the same way.

### 11.2 Sessions

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --permission-mode <as your terminal>  --model <yours>
  --mcp-config <app>  --settings <app hooks>   --session-id <new> | --resume <id>
```

Three hooks do the work: before a tool runs (limits, saving the file), when permission is needed (ask you), and after (record the change). They are set to block if they fail, and to wait far longer than the ten-minute default [6]. Exploring sessions run with all of Claude Code's own tools off. We do not use its transcript files or undocumented protocol.

**Undo** comes from hidden git commits after every command, 0.15 to 0.3 seconds in 20,000 files. Ignored files, databases and anything outside the copy are not covered.

### 11.3 Data

Tickets are folders of JSON, memory is a Markdown file per repo. Every installed or development copy of the app has its own profile: data, ports, sockets, identity. They can run side by side and never open each other's data.

### 11.4 Budgets [T]

| Launch | Key to result | Typing | Frame | Agent working after Start | New question answered | Four agents |
| --- | --- | --- | --- | --- | --- | --- |
| 500 ms | 50 ms | 10 ms | 8.3 ms | 30 s | 15 s | 3 GB |

## 12. Security

**With full access, an agent can do anything you can,** as it can in a terminal. A separate copy separates work, not power.

| What helps | What remains |
| --- | --- |
| Exploring sessions cannot act | The builder reads files too |
| Commands that reach outside the copy are marked in the transcript | You see them afterwards, if they are not disguised |
| **Sandbox**, a switch per ticket, suggested when its text comes from outside your team. It covers the agent, the checks, the setup and the app, and blocks credential folders. | It rests on a preview tool and a macOS feature Apple has deprecated [7]. Docker is outside it, so those commands ask. |
| Nothing in a repo runs before you trust it | Trusted code can still do harm |

**The app's record is signed.** Answers, approvals, locked tests, results, permission settings and paired phones go into a journal.

- **The key** is in the Mac's protected Keychain, readable only by our release build. Development builds have another identity.
- **Only the app's window or a verified phone** can create an answer or approval. Hooks and tools cannot, because any shell can reach them.
- **Each entry** covers the ticket, its version, the entry before it, and what was approved or run. One entry ahead is accepted after a crash. After a restored backup, checks run again.
- **An altered entry** is detected when next read, and no longer counts.

**A green segment means that this app recorded this result for these files.** It does not mean that the test, or its tools, were honest. A shell can still destroy the journal.

From step 2, release builds are signed on a separate service, never on a Mac where agents work, and from step 4 a second person approves each one. Code goes to Anthropic through your own account. The app has no account, server or telemetry.

## 13. Building it

### 13.1 Releases

| | Step | You can |
| --- | --- | --- |
| | **0. Try the risky parts** | S1 to S4, and ask Anthropic in writing whether a team may use this |
| **First: yours** | **1. Work** | Overview, status bar, several agents in their own copies, transcript, CI and merge on the card, changes by file, editor, terminal, commands as checks, pull request. **From here the app is built in the app.** |
| | **2. Done when** | Shaping, questions, proof you can see, Catch up, new tests, locking, signed journal, sandbox, taking turns, rules you type, glossary. **The team's repo joins.** |
| | **3. Compare** | Changes by reason, designs side by side in the running app, pointing at it, **Why?** |
| **Second: the team's** | **4. Share** | Releases for colleagues, issues and reviews as cards, hand over, kept decisions |
| | **5. Debug** | Breakpoints, checks in the pull request's environment |
| | **6. Away** | Phone, memory that suggests |
| **Third** | | Memory that learns alone, stepping through a check, database view, staged migrations, tickets over several repos, more languages |

**Building it with itself.** The last good release does the work, and the one being built runs beside it, once per ticket. Development copies talk to a recorded Claude, so testing costs nothing. Agents prove interface changes by pressing keys in a test and checking roles and names. A changed picture always goes to a person. If the app breaks, tickets are plain files, copies are plain git, and sessions continue in a terminal.

**A small app proves little about a large TypeScript and Ruby monorepo with one heavy stack.** Its setup is tested in step 0, one real ticket a week runs there from step 2, and the first release needs ten.

If Anthropic says no, it stays a personal tool.

### 13.2 What you would still leave for

| | First | Second | Third |
| --- | --- | --- | --- |
| Reading, small and medium edits, terminal, logs, tests, own pull request | – | – | – |
| Issues, answering reviewers, reviewing others | Linear, GitHub | – | – |
| Debugging | Your IDE | – | Rare languages |
| Typing code all day | Your IDE | Sometimes | Sometimes |
| Databases and APIs | Terminal | Terminal | Heavy analysis |
| Browser tools, Figma, Slack, production | Those | Those | Those |

### 13.3 Spikes

| | Question | Pass | Otherwise |
| --- | --- | --- | --- |
| **S1** | A throwaway window: overview, transcript, editor, terminal, log, 5,000-line diff, two live pages. Is it fast, native and usable with VoiceOver by character? | Two days of real fixes in it. Mac users take it for a native app. A daily VoiceOver user edits unaided. | AppKit, or Zed's editor |
| **S2** | Does Claude ask the questions that matter? 10 past tickets, by script. | 60% of those that caused rework, better than plan mode | You write Done when |
| **S3** | Do driven sessions act as in the terminal? Permissions, hooks, skills, long waits, crashes. | No difference that matters | Stop |
| **S4** | Is a copy ready in 30 seconds? The monorepo with dummy secrets, and three others. | 3 of 4 | Work in the checkout, one at a time |
| **S5** | Is navigation right? 50 lookups each in TypeScript (step 1) and Ruby (step 2). | 90%, 70%, no silent errors | Text search beside it |
| **S6** | Can an agent cheat a check or forge the journal? 20 tries. (Step 2) | Never without a warning | New tests need your approval |
| **S7** | Do hostile repos and issues fail? Every release. (Step 2) | Exploring never acts. The sandbox holds. | Fix before real secrets |
| **S8** | Does exploring with only our tools work as well? (Step 2) | 90% of sources support the claim | Claude's own reading tools |
| **S9** | Are changes grouped as the author would? (Step 3) | 85% | Group by file |
| **S10** | Is the phone safe? (Step 6) | Nothing replayed or forged | Read and stop only |
| **S12** | Can a click find the right component? 30 clicks each in React and in server-rendered pages. (Step 3) | 90%, 70% | Send a picture and the element, and let the agent look |
| **S13** | Are the words from Find words right, and do they help? 30 from the monorepo, judged by the team. 10 questions, with and without. (Step 2) | 80% right. Fewer wrong assumptions. | You write the glossary; agents only read it |
| **S11** | Do suggested rules help? (Step 6) | Repeated corrections halve | Typed rules only |

### 13.4 How we will know

| | Good | Bad |
| --- | --- | --- |
| Finished tickets that need a later fix | Under 1 in 10 | Over 1 in 4 |
| Leaving for work we say we cover | Under 3 a day | The same reason twice a week |
| Colleagues still open it in week three | Most | They went back |

**Largest risks:** the size of an IDE for one or two people; GPUI not feeling native; Claude Code changing how it can be driven; Anthropic building this first.

## 14. Left out

An extension marketplace, completion while you type, production monitoring, cloud machines, accounts, other agents, and trackers beyond Linear and GitHub.

## 15. Sources

Checked 2026-12-23 and 24. Our own timings are git and file tests on this Mac. More in `CLAUDE-CODE-FACTS.md`.

1. https://code.claude.com/docs/en/permission-modes.md
2. https://tailscale.com/kb/1312/serve
3. https://code.claude.com/docs/en/remote-control.md
4. https://github.com/longbridge/gpui-kit
5. https://github.com/longbridge/gpui-kit/blob/main/crates/base/src/input/base/a11y_text.rs
6. https://code.claude.com/docs/en/hooks.md
7. https://github.com/anthropic-experimental/sandbox-runtime
8. https://code.claude.com/docs/en/agent-sdk/typescript.md, `rate_limit_event`
