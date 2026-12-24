# Groundwork: product and engineering plan, v2

*Groundwork is a working name. It avoids "Claude Code" as Anthropic's terms require. No trademark search has been done.*

**[A]** marks an assumption we have not verified. **[T]** marks a target we chose, not a measurement. Bracketed numbers refer to section 17. All code, file names and figures in the examples are invented.

---

## 1. The thesis

Every prompt leaves decisions unmade. The agent makes them for you, silently, and you find out in code review, when changing your mind is expensive.

**Groundwork finds those decisions before the build and puts each one in front of you as something you can look at and pick.** The ticket is your request plus the decisions.

The object at the center is the **decision**, shown as a **table**:

- **Columns are options.** Usually two or three. One can be "Today", meaning how the code works now.
- **Rows are questions.** "Where do we already do this?" "What happens if it arrives twice?" "What does it look like empty?"
- **Cells are evidence:** real code from your repo, a clickable design, or changes from a prototype. Text in a cell is capped at 140 characters.

There are two gestures. **Ask a question and you get a row**, answered for every option. **Pick a column and the decision is made.**

### 1.1 Why it is not something that already exists

| It is not | Because |
| --- | --- |
| A clever prompt | A prompt can draw a comparison table. It cannot check its own quotes against the disk, prove that no change was left out of a comparison, or tell you next week which decisions were made without you. The app does those itself, without a model (sections 5.1, 4.2, 7). |
| A chat window | A chat answer scrolls away and covers whichever option you mentioned. Here every option gets the same question, side by side. |
| A markdown spec generator | You never review a generated document. You pick between things you can see, then read one screen. |
| A parallel-agent runner | Agents run only to inform a choice, and prototypes are thrown away. Claude Code builds the real thing, wherever you already use it. |

### 1.2 One layout for four jobs

| Job | Columns | Rows |
| --- | --- | --- |
| Compare patterns, or possible causes of a bug | The patterns or causes | Real uses in the code, then your questions |
| Choose a design | Designs | Screen states: empty, typical, many, failed |
| Compare two prototypes | Idea A, Idea B | The jobs the code does, core difference first |
| Check the result | Decided, Built | Your decisions |

### 1.3 Principles

1. **You can always send.** An open decision never blocks. The ticket says plainly that nobody decided it.
2. **The app shows code; the model only points at it.** Excerpts are read from disk, never copied from a model's reply.
3. **Anything Claude concluded looks different from anything the app read**, on every screen and in the sent ticket.
4. **Nothing you decided changes unless you change it.** The nearest competitor's spec can update itself to match a wrong implementation, by its vendor's own account [1]. Groundwork reports the mismatch.
5. **It never changes an existing file or starts your stack.** No git worktrees, containers or dev servers. The app adds files only to two git-ignored folders of its own (sections 3.4, 6.2).

---

## 2. Effort in proportion

The number of decisions sets the amount of ceremony. There are no modes, templates or phases.

### 2.1 What counts as a decision

Claude proposes a decision only if at least two options are reasonable **in this repo**, the difference would be noticed by a user, an operator or the next engineer, and nothing in the repo already settles it.

| State | Meaning |
| --- | --- |
| **Open** | Yours to make. At most seven, costliest to reverse first. |
| **Waiting** | You asked a named person (section 3.6). |
| **Made** | You picked. |
| **Left to Claude** | You pressed `D`, or it fell below the limit of seven |
| **Settled by the repo** | `CLAUDE.md` or a consistent convention answers it. The code that settles it is attached. |

The last two are folded to a count. You can open any of them and decide it yourself.

A decision can depend on others ("which queue?" depends on "use a queue?"). It appears once they are made. If you later change a parent, its children keep their picks and are marked **Recheck**.

### 2.2 What this means by size

| Work | What happens |
| --- | --- |
| A fix you already know, or a bug you would chase in a terminal that is already open | Skip the app. A session that finds the bug can fix it in one go. |
| Small change, nothing open in that repo | Hotkey, type, `⌘⏎`. Claude Code opens there with your text waiting. |
| Bug with several possible causes | The causes become columns. "What would the logs show?" is a row. |
| Feature | Two to five decisions, 5 to 20 minutes **[T]** |
| Subsystem | Up to seven at once, more as parents resolve, over several sittings |

---

## 3. The screens

There is one window and one global panel. Six keys cover most use: `Space` open, `/` ask, `1`–`4` pick, `D` leave to Claude, `⌘⏎` send, `?` all keys. Everything else is a button on the selected cell and a menu item with its key beside it. All shortcuts can be changed.

### 3.1 New (global panel, `⌃⌘G`)

```
┌──────────────────────────────────────────────────────────┐
│ billing ▾  +                                             │
│ Retry failed webhook deliveries. Right now we drop them. │
│                                         Look ⏎  Send ⌘⏎  │
└──────────────────────────────────────────────────────────┘
```

Paste text or images. **Look** opens a ticket and finds decisions. **Send** opens Claude Code with exactly the text in the field, or shows the Send screen (section 6) if there are images or the text is too long for a link. Invisible characters in pasted text are shown. `+` adds more repos to read, for changes that cross services.

**From a Claude Code session you are already in**, say "open those two in Groundwork". A tool that you add to Claude Code once, with a command the app gives you, creates a ticket with the options as columns, and passes along the code locations that session found. From a shell, `groundwork "…"` does the same for the current directory. Either way the ticket waits for your `⏎`.

### 3.2 Ticket (the main screen)

```
┌────────────────────┬────────────────────────────────────────────────────────────────┐
│ Retry failed       │ Where do retries live?          Prototype · Ask someone · ···  │
│ webhook deliveries ├──────────────┬────────────────────────┬────────────────────────┤
│                    │              │ 1  Job retries         │ 2  Outbox table      + │
│ Looking · 41 files ├──────────────┼────────────────────────┼────────────────────────┤
│ search retry_on 14 │ In billing   │ email_job.rb:12–31     │ ledger_outbox.rb:8–44  │
│                    │   5 places   │  retry_on Timeout,     │  scope :due, -> {      │
│ 3 open             │              │    attempts: 5         │    where(sent_at: nil) │
│ ▸ Where do retries │              │ +2          ▌quoted    │ +1          ▌quoted    │
│   live?            ├──────────────┼────────────────────────┼────────────────────────┤
│   When do we give  │ Redis        │ Queued retries are     │ Rows stay in Postgres. │
│   up?              │ restarts     │ lost.                  │                        │
│   Who sees         │              │ ░ guess                │ ╎ ledger_outbox.rb:15  │
│   failures?        ├──────────────┼────────────────────────┼────────────────────────┤
│ 1 made             │ Arrives      │ Sent twice, at step 3  │ Second one is skipped  │
│ 1 left to Claude   │ twice        │ ╎ deliver.rb:40        │ ╎ ledger_outbox.rb:22  │
│ 3 settled          ├──────────────┴────────────────────────┴────────────────────────┤
│ + Decision  Send   │ Ask                                                          / │
└────────────────────┴────────────────────────────────────────────────────────────────┘
```

**Four marks say what a cell rests on.** The app assigns them by rule. Claude does not grade itself.

| Mark | Rule |
| --- | --- |
| `▌ quoted` | Only what the app read or counted. No sentence of Claude's. |
| `╎ inferred` | Claude's conclusion, linked to code the app has confirmed is there |
| `░ guess` | Claude's conclusion with no code behind it |
| `▪ yours` | You, or a named person, supplied it |

**Status is always visible** at the top left: **Looking**, with the file count and latest search, then **Done · 58 files · 3 decisions**, or **Stopped**. "Done · 0 decisions" can never be mistaken for "still looking". A Look stops by itself after three minutes and offers **Continue**.

**Activity** (`A`) opens the full live list: every file read, every search, every rejected quote, tokens used, and the exact command line. **Resume in terminal** copies the command that opens this session in Claude Code.

**Claude's pick stays hidden until you open a cell in that decision or press `R`.** It then appears as `◆` on the option and on the one row that decides it. If you pick first, you see whether Claude agreed. A recommendation shown first gets followed, and the reason for it never gets read.

**Ask** makes a row. Whatever is selected goes with the question. `+` at the end of the header adds an option, from text or a pasted image, and existing rows are answered for it.

**The other actions**

| Key | Action |
| --- | --- |
| `I` | **Explain** the selected word, lines or cell in plain language, using your code. It opens as a side note: no length cap, one at a time, no replies, not part of the ticket. |
| `X` | **Challenge** the cell: **Correct** or **Disprove** (section 5.3) |
| `E` | Write the cell yourself. Your words or image stay exactly as entered, and later answers take them into account. |
| `U` | **Matches**: every place the selected name appears, as excerpts. Labelled "text matches", never "all callers". |
| `O` | Open in your editor at that line, in the right project: IntelliJ, VS Code, Cursor, Zed or Xcode |
| `P` | Prototype the options (section 4) |
| `M` | Mark a row **Must hold** (section 3.5) |
| `N` | Move this decision to a new ticket. The old ticket lists it under "Not in this ticket". |
| `⌫`, `⌘Z`, `⌘.` | Remove, undo, stop |

After a pick, the chosen column widens, the others fold, and focus goes to the next open decision. Arrow keys open a folded column. The motion takes 180 ms, can be interrupted, and is off under Reduce Motion. Type is the system font and SF Mono on a 4-point grid. Colour is kept for state, so your code and designs are the most colourful things on screen.

### 3.3 Spread (`Space` on a code cell)

This is the "five files, neatly arranged" screen.

```
┌─ In billing ───────────────────────────────────────────────────── 5 places · Esc ┐
│ 1  Job retries      newest use 2023     │ 2  Outbox table      newest use Nov 2026│
│ ┌ email_job.rb ──────────── 12–31 ┐     │ ┌ ledger_outbox.rb ───────── 8–44 ┐    │
│ │ class EmailJob                  │     │ │ class LedgerOutbox              │    │
│ │▌  retry_on Net::Timeout,        │     │ │▌  scope :due, -> {              │    │
│ │▌    wait: :exponential,         │     │ │▌    where(sent_at: nil)         │    │
│ │▌    attempts: 5                 │     │ │▌    .where("next_at < now()") } │    │
│ └─────────────────────────────────┘     │ └─────────────────────────────────┘    │
│ ┌ sync_crm_job.rb ────────── 5–19 ┐     │ ┌ audit_outbox.rb ───────── 10–38 ┐    │
│ │▌  retry_on Crm::RateLimited,    │     │ │▌  scope :due, -> {              │    │
│ └─────────────────────────────────┘     │ └─────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- Lines that make up the pattern carry a bar. The rest is dimmed, except under Increase Contrast.
- **Newest use** comes from git history, read by the app. It shows which pattern the team is moving toward, so nobody copies the one being retired.
- Excerpts are cut to the enclosing function or class with Tree-sitter (a source-code parser). Near repeats fold with a count.

You can use this for plain curiosity. "How do we handle retries?" needs no ticket.

### 3.4 Designs, for UI decisions

Columns are designs and rows are **states**: empty, typical, many, failed. `+ Row` suggests **Narrow**, **Dark**, **Keyboard** and **Large text**. Agents tend to build the happy path. Choosing designs in their crowded and failed states puts those states in the ticket.

A design is drawn in one of two ways, and its header says which:

- **Preview: your real components.** If Storybook (a tool that shows UI components on their own) is already running, Claude writes each option as a story that uses your components, tokens and sample data. All options exist at once, in your own design system. If there is no useful sample data, you paste some.
- **Sketch: a drawing.** Without Storybook, each option is one self-contained HTML page in the style of your product. It is good for layout, not for fine detail.

A preview adds story files to one new folder, `__groundwork__`, where your Storybook already looks. **It never changes an existing file.** The folder is ignored by git on your machine only, through `.git/info/exclude`, and is emptied when the ticket is sent or closed. The app asks once per ticket, showing the source.

**Looking.** In the table, designs appear at actual size, cropped around what differs. `Space` opens one live.

- `←` and `→` move between options in place. `B` swaps with the one you saw last: tap to switch, hold to peek. State, scroll position and focus carry over. If you are typing inside the design, `⌘B` does the same.
- **What differs** is a list beside the design, computed from the two pages: "Header 44 → 56 px", "Archive button: end of bar → start". It gives numbers to a designer and an equal path to someone who cannot see the pictures.
- **Elements** lists what is on the page. Pick one there or with `⌥`-click, then ask: "2 px more", "make this primary". The change applies to that option in every state.

Designs use semantic HTML, so the keyboard and VoiceOver work in them. Every state also has a one-line description.

### 3.5 Scenarios, for system decisions

**A row can be a scenario.** Type "the worker dies halfway" and each option answers with what happens. `Space` shows the steps side by side:

```
│ 1  Job retries                       │ 2  Outbox table                        │
│ 1 Invoice is settled   ╎ billing:88  │ 1 Invoice is settled   ╎ billing:88    │
│ 2 Job is queued        ╎ deliver:31  │ 2 Row is saved, same transaction  new  │
│ 3 Worker dies          ░ guess       │ 3 Worker dies          ░ guess         │
│ ✕ Delivery is lost     ╎ deliver:40  │ 4 Next run picks it up new             │
```

Steps that match line up. Steps that do not exist yet read **new**. An outcome is reasoning over code, not a simulation, so it is never marked as quoted. The order of steps, and whether they share a transaction, are claims with marks of their own.

When a decision touches a contract or stored data, Claude must add the rows **Old and new running together** and **Rolling back**.

`M` marks a scenario **Must hold**. It goes into the ticket, and the result is checked against it.

### 3.6 People and tickets

**Ask someone** (`W`): type a name. The app copies a short question with its options, ready for Slack. The decision shows **Waiting · Priti**. Paste the reply and it is stored as hers. A teammate's objection to a decision goes in the same way.

**Tickets** (`⌘0`) lists everything, grouped by what needs you: **Recheck**, **Open**, **Waiting**, **Sent, not checked**, **Done**, each with a count.

**Record** (`⌘E`) saves the ticket as one read-only HTML file that opens in any browser: tables, every option with why it lost, excerpts with their commit, designs in every state, must-holds. It contains no scripts. **Save as Markdown** gives the same content without pictures, for committing to the repo. A record is a dated snapshot. The app shows how many excerpts it contains before saving.

### 3.7 First run

The app opens on a finished sample ticket, stored in the app, with no Claude call. It asks for three things: open a cell, ask the prepared question, pick. Then **Choose a repo**.

---

## 4. Prototypes

`P` on a decision builds two options as patches, in parallel, while you work on other decisions. The button shows the usual cost, from your own past prototypes: **Prototype · ~180k tokens**.

A prototype shows the shape of a choice. Claude is told to stub whatever does not differ, write no tests, and stay under about 300 changed lines **[T]**. Prototypes are never merged and never sent to the building agent. For how something looks, use designs. Prototypes are for how code is arranged.

### 4.1 No worktree, no copy, no second stack

A prototype's edits go to an **overlay**: only the changed files, kept in the app's own folder. The app supplies every read and search the session makes (section 9.3), so the session sees its own edits laid over your checkout, and your checkout never changes.

The cost is that a prototype has not been compiled or run. Its header says **Not run**.

### 4.2 Where they differ

Two designs may spread the same job over different files, so a diff grouped by file hides the choice. Groundwork groups by **what the code does**.

```
┌─ Where do retries live? ─────────────────────────────────── 34 of 34 changes placed ┐
│                     │ A  Job retries   Not run   │ B  Outbox table   Not run        │
│                     │ 6 files · 121 lines        │ 9 files · 208 lines              │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ ● Decides whether   │ 1 file ████                │ 3 files ██ ███ █                 │
│   to try again      │ webhook_job.rb             │ webhook_outbox.rb                │
│                     │                            │ flush_outbox.rb                  │
│                     │                            │ delivery_policy.rb               │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ ● Remembers         │ –                          │ 2 files ████                     │
│   attempts          │ Redis, already there       │ migration, webhook_outbox.rb     │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│   Sends the request │ 1 file █                   │ 1 file █                         │
├─────────────────────┴────────────────────────────┴──────────────────────────────────┤
│ ▸ Same in both                 4 files     ▌quoted                                   │
│ ▸ Boilerplate                  3 files     ╎ inferred                                │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

`●` marks the core difference. `Space` opens the changes for one job side by side, whatever files they are in. "The core is one file here and three files there" is the first thing you see.

**The grouping is checked.** The app splits both patches into changes and finds the ones that are identical. Only those are **Same in both**. Claude assigns the rest to jobs. The app confirms that every change is placed exactly once and shows the count. Anything left over appears at the top as **Unsorted**. Boilerplate is Claude's opinion, so it is marked and folded, never hidden.

---

## 5. Truth

### 5.1 How a claim is tied to code

Claude submits code as an **anchor**: repo, path, line range and the exact text it believes is there. The app reads the file and compares. On a match the excerpt appears, read from the file. On a mismatch the tool returns the real text and Claude tries again. After three failures the cell is a guess. Rejected attempts are listed in Activity.

Counts and absences are the app's own work. "5 places" is its count of confirmed anchors. "Not found in billing, ledger" names the repos searched, and the searches are listed under `Space`. Code that lives in a library reads **Not in repo**, and claims about it are guesses.

An anchor proves the code exists. It does not prove that Claude read it correctly or found every example. That is why a conclusion is never shown as quoted.

### 5.2 When Claude is unsure

If the options are close, Claude can decline to pick. For a bug, a cause is always shown as inferred or a guess, never as quoted, even when there is only one.

### 5.3 When Claude is wrong

`X` offers two actions:

- **Correct:** say what is wrong. The cell is redone, and your correction goes into the ticket.
- **Disprove:** a fresh session gets only the claim and tries to refute it from the code. The cell then reads **Held up** or **Disputed**, with the contrary code beside it.

If you correct, dispute or overwrite the row that decided a pick, the decision is marked **Recheck**.

### 5.4 When the code moves

When you open a ticket, the app looks for each anchor's text again and **reruns every stored count and search**. This uses no model.

| Found | Shown |
| --- | --- |
| Same text, even if it moved | Nothing |
| Text changed or gone | **Changed** or **Gone**, with before and after |
| A count differs, such as a sixth place writing to that table | **5 → 6**, with the new one first |

Affected decisions are marked **Recheck**. Your pick stays, and Claude runs only when you press **Refresh**.

---

## 6. The handoff

### 6.1 What you see: `⌘⏎`

```
┌─ Send ─────────────────────────────────────────── 2.9k characters · 1 attachment ┐
│ Retry failed webhook deliveries.                                                  │
│                                                                                   │
│ DECIDED                                                                           │
│ 1. Retries live in an outbox table.                                               │
│    Why: rows stay in Postgres if Redis restarts. [inferred, ledger_outbox.rb:15]  │
│    Not job retries: queued retries are lost. [guess]                              │
│    Follow: app/models/ledger_outbox.rb:8-44                                       │
│ 2. Give up after 24 hours, then mark the endpoint failing.                        │
│                                                                                   │
│ UNANSWERED. Do not choose. Build so either answer fits, or stop and ask.          │
│ 3. Who sees failures? Waiting for Priti.                                          │
│                                                                                   │
│ LEFT TO YOU. Say what you chose.                                                  │
│ 4. Batch size. Suggestion: 100. [guess]                                           │
│                                                                                   │
│ SETTLED BY THE REPO                                                               │
│ 5. Exponential backoff. [inferred, email_job.rb:14]                               │
│                                                                                   │
│ MUST HOLD                                                                         │
│ a. The same event arriving twice is delivered once.                               │
│                                                                                   │
│ NOT IN THIS TICKET                                                                │
│ Manual resend button.                                                             │
│                                                                                   │
│ When you finish, list every decision you made that is not above.                  │
├───────────────────────────────────────────────────────────────────────────────────┤
│ + Note                                               Copy ⌘C      Claude Code ⌘⏎  │
└───────────────────────────────────────────────────────────────────────────────────┘
```

**This is everything the building agent receives.** A template arranges it. Words that Claude wrote are tinted, and each conclusion carries its mark into the text. Clicking a line returns to its decision, `⌫` strikes a line, and **Note** adds your own words.

**Designs are sent as pictures plus the words you already saw:** the state descriptions, the What differs list, and, for previews, component names, props and tokens. The HTML is never sent. The builder uses your real `<Drawer>` instead of copying sketch markup, and nothing hidden in the HTML can reach it.

Tickets about a bug also start with "Reproduce it with a failing test first", which you can strike.

### 6.2 How it gets there

- **Claude Code** opens your terminal through the documented `claude-cli://` link [2], with the text filled in and not submitted. You press Enter.
- That link holds 5,000 characters [2]. Longer tickets and pictures go in a visible folder, `.groundwork/`, ignored through `.git/info/exclude`, and the prompt points there. Every attachment opens from the Send screen.
- **Copy** works everywhere else: Claude Desktop, Linear, a pull request. For teammates, attach the Record.

The build starts in a **fresh session**, because the exploring one is full of rejected ideas.

---

## 7. Checking the result

Press `C` on a ticket and choose a branch, or your uncommitted changes. The app reads the branch through git, so nothing is checked out. **Send** and **Copy** both record the starting point.

```
┌─ Check ──────────────────────────────────────── main..retry-webhooks · 41 of 41 changes placed ┐
│                          │ Decided                    │ Built                                  │
│ ✕ Give up after          │ 24 hours, then failing     │ 10 attempts, about 17 hours            │
│                          │                            │ ╎ delivery_policy.rb:12                │
│ ? Worker dies halfway    │ Loses nothing              │ No test found                          │
│ ✓ Where retries live     │ Outbox table               │ ╎ webhook_outbox.rb:1–52               │
├─ 2 made without you ─────┴────────────────────────────┴────────────────────────────────────────┤
│ Payload is stored in plain text      ╎ create_webhook_outbox.rb:9    Elsewhere: encrypted, 3   │
│ Rows are deleted after 7 days        ╎ prune_outbox_job.rb:4         Elsewhere: not found      │
├────────────────────────────────────────────────────────────────────────────────────────────────┤
│ ▸ Not this ticket   3 files                                          Send back 2 · Copy        │
└────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Kept, Broken or Unclear.** Kept and Broken need an anchor in the changed code. Otherwise it is Unclear.
- **Made without you** lists decisions the builder took that you never saw, with what the repo does elsewhere, so you can judge them.
- **Accept** changes your decision to match. **Send back** starts a follow-up prompt. **Copy** gives the same text for a teammate's pull request.
- Must-holds show the covering test or **No test found**. The app does not run tests, so it says **Test found**, never "passed".
- For a design, the chosen picture is shown and **you** mark Kept or Broken. Claude cannot judge looks from class names.
- `⌫` moves a file to **Not this ticket**, and `⌘Z` brings it back.

Check works on any ticket, including one that is only a pasted plan with no decisions in it. A fresh session does the checking. There are no line comments, approvals or CI here, because Claude Desktop and your code host already do that well.

---

## 8. Three walkthroughs

### 8.1 A bug with an unclear cause

1. `⌃⌘G`. "Invoices sometimes get a duplicate line after a retry", with a stack trace. `⏎`.
2. **Looking · 23 files**. Then **Done · 1 decision**: "What is the cause?" The columns are **No idempotency key**, **Commit after the call** and **Listener registered twice**.
3. The row **What the logs would show** separates them. You check the logs: two different request IDs. `E`, and you type that in.
4. That rules out the third. You press `X`, **Disprove**, on the second. **Disputed**: the transaction wraps the call. `1`.
5. `O` opens IntelliJ at the line and you fix it yourself. Or `⌘⏎`, and the ticket says "Likely cause [inferred]" and "Reproduce it with a failing test first".

### 8.2 Two patterns, two prototypes

1. In your terminal, Claude has just suggested two ways to retry webhooks. "Open those two in Groundwork." The ticket appears with both columns. `⏎`.
2. `Space` on **In billing**. Three files use job retries, none newer than 2023. Two use an outbox table, one from last month. You did not know about `audit_outbox.rb`.
3. `/`, "Redis restarts". Option 1 loses queued retries, says a guess. `X`, **Correct**: "We fsync every second." The cell is redone: "Up to a second is lost."
4. That makes it closer. `P` builds both. Meanwhile you settle **When do we give up?** and send **Who sees failures?** to Priti.
5. **Where they differ** opens. A decides everything in one file. B spreads it over three, but keeps attempts where a page can query them. Four files are the same in both, and you skip them.
6. `2`. Claude agreed, because of the Redis row.
7. You add "arrives twice" and "worker dies halfway" and mark both Must hold. `⌘⏎`, read one screen, `⌘⏎`, Enter.
8. After lunch, `C`. One broken, one unclear, two made without you. You accept the seven-day deletion and send back the other two.

### 8.3 A UI decision

1. "Let people archive several invoices at once." **How does selection work?** has three previews made from your own table component, because Storybook is running.
2. The **Many** row settles one: the per-row menu needs 500 clicks. `⌫`.
3. `Space`, then `B`. **What differs** says "Table moves 12 px when selection starts". You pick the header in **Elements** and ask for "same height as the normal header".
4. You add the **Keyboard** row. In the bottom-bar version, focus jumps past the whole table. `2`.
5. The ticket names your `<DataTable>` and `<SelectionHeader>`, with a picture of each state, including the one where 3 of 500 fail.
6. `⌘E`, and the record goes to Dana, who is building it and does not have the app.

---

## 9. Architecture

### 9.1 Stack: Swift, AppKit first

| | AppKit + SwiftUI (chosen) | Rust, GPUI + gpui-kit | Tauri or Electron |
| --- | --- | --- | --- |
| Designs inside a scrolling table | `WKWebView` is an ordinary view that clips and scrolls | The available webview crate is experimental and draws over everything in its bounds. Its README recommends a separate window or popup [3]. | Native to the approach |
| Code display | Good for excerpts | Excellent | Good |
| Accessibility | Mature APIs, though a custom table still needs its own work | Forks document support. We found no official statement on VoiceOver quality [4]. | Mature |
| Speed | High if the table avoids SwiftUI | Highest | Adequate, more memory |
| API stability | High | No stability promise in the announcement [5] | High |
| Platforms | macOS only | macOS, Windows, Linux | All |

**The main screen mixes native text and live web content in one scrolling grid.** AppKit does that with ordinary views, and in GPUI it is the known weak spot. GPUI would win if this were mainly a code editor.

Core Animation and WebKit already composite on the GPU, which covers scrolling, folding and swapping designs. We write no Metal unless S1 misses its budget.

**Weaknesses we accept.** macOS only: a port means rewriting the interface. SwiftUI is limited to the panel, settings and small static pieces. The closest ready-made code view says it is not ready for production [6], so we build a small read-only excerpt view on `NSTextView`, with Tree-sitter colouring.

### 9.2 Processes

```
 Groundwork.app ──── reads repos, runs searches and git, checks anchors, stores tickets
   │ spawns                         ▲
   ├─ claude (explore) ─────────────┤  each starts groundwork-mcp,
   ├─ claude (prototype A) ─────────┤  a small helper that passes
   ├─ claude (prototype B) ─────────┘  tool calls to the app
   └─ web views (at most two live)
```

At most three `claude` processes run at once. Further work queues, and the queue is visible. A system notification says when a prototype or check finishes while you are in another app.

### 9.3 Driving Claude Code

The app runs your own installed, unmodified, signed-in `claude`. It never sees credentials.

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --session-id <uuid>
  --tools ""  --permission-mode dontAsk  --allowedTools "mcp__groundwork__*"
  --strict-mcp-config --mcp-config <file>
  --setting-sources user --settings '{"disableAllHooks": true}'
```

**Claude Code's own tools are all off** [7]. Claude can act only through tools the app provides over MCP (Model Context Protocol, the documented way to add tools). This one choice does a lot of work:

| Tool | What the app does |
| --- | --- |
| `read`, `search`, `list` | Resolves the path, including symlinks. Refuses anything outside the ticket's repos and anything your deny rules or the secret-file list cover. Hides strings that look like credentials. Adds overlays for prototypes and git branches for Check. |
| `history` | Fixed read-only git queries: log, blame, dates |
| `propose_decision`, `add_option`, `fill_cell`, `suggest` | Checks anchors, enforces the 140 characters, assigns marks |
| `write_design`, `edit_overlay`, `place_change` | Writes only to the app's folder and the preview folder |

Every call is recorded, so the live Activity view, the audit log and the rerunnable counts are the same data. Invalid calls return an error, and Claude corrects itself. Cells appear one at a time.

- **Project settings are not loaded.** A repo cannot add hooks, servers, environment variables or allow rules to these runs. The app reads the repo's `CLAUDE.md` and rules itself and passes them on as text, because conventions are what settle most decisions.
- **Your skills** can be included per repo, by name, as text. Your other MCP servers and hooks are off, and Activity lists what is off. Hooks from an organization's managed settings still run [8].
- **Environment.** `claude` gets a short allowlist of variables, not your whole shell. A login shell can wrap or decorate the command, as this machine's does, so the app resolves the binary once, runs it directly, and skips output lines that are not JSON.
- **A warm start.** Opening the panel starts an idle process, which hides startup time. One is kept, for ten minutes.
- **Prototypes** continue from the exploring session with `--fork-session`.
- **Model.** Your Claude Code default, or one you choose in settings.
- **Not used:** `--bare`, which ignores subscription sign-in; transcript files; the undocumented control protocol.

### 9.4 Data

One folder per ticket in `~/Library/Application Support/Groundwork/`, as plain JSON written atomically after each change. There is no database. We would add SQLite if the ticket list took over 100 ms to load.

```
Ticket    id, repos[], request, images, state, notInTicket[], usage, sessionId,
          baseline {commit, changed file copies}
Decision  id, title, state: open|waiting|made|left|settled, askedOf?, options[], rows[],
          picked, suggested {option, decidingRow}, dependsOn[]
Option    id, name, design?, prototype?
Row       id, question, kind: code|text|scenario|state|job, mustHold
Cell      option, row, text, basis: quoted|inferred|guess|yours, author?, anchors[], steps[]?
Anchor    repo, path, lines, text, commit, status: ok|changed|gone
Search    query, repos[], count
Activity  append-only log of tool calls, text sent, approvals
```

The ticket is the source of truth and a Claude session is a cache. If resuming fails, a new session starts from the ticket. Changed-file copies pass the same secret rules and are deleted once the ticket is checked, or after 30 days, together with the activity log.

---

## 10. Performance budgets

These are measured on an M5 with 32 GB using `os_signpost`, in an automated run with a ticket of 7 decisions × 4 options × 12 rows, once with VoiceOver on. A regression over 10% fails the build. All are targets **[T]**.

| The app | Budget |
| --- | --- |
| Cold launch to usable window | 500 ms |
| Hotkey to panel accepting text | 100 ms |
| Key press to visible result | 50 ms |
| Scrolling, 99th percentile frame | 16 ms, aiming for 8.3 at 120 Hz |
| Spread with 10 excerpts | 150 ms |
| Reopen a ticket and recheck 100 anchors and 30 counts | 1 s in a 50,000-file repo, 5 s in 6 million lines, in the background |
| Swap two designs | One frame |
| Memory without live designs | 300 MB |

| Waiting on Claude | Median | 90th percentile |
| --- | --- | --- |
| First decision | 20 s | 45 s |
| Look finished, small bug | 45 s | 90 s |
| Look finished, feature | 90 s | 3 min, then it stops |
| New row answered | 15 s | 30 s |
| First design / one redrawn | 40 s / 15 s | 90 s / 30 s |
| Check, 40 changes | 90 s | 3 min |

We found no published figures for Claude Code's speed, so S2 replaces these with measurements. Nothing in the interface blocks while waiting, and the status line shows real work, not a spinner.

Pictures of designs are rendered in one shared off-screen web view, one at a time. At most two designs are live.

---

## 11. Failure and recovery

| What happens | What you see | What the app does |
| --- | --- | --- |
| `claude` missing or signed out | **Claude Code not found** · Choose / **Signed out** · Open Terminal | Existing tickets stay usable. |
| Network drops | **Offline · 2 queued** | Questions are saved. They run by themselves when the network returns. Reading, picking, records and Copy all work. |
| Session dies | **Stopped** · Resume | One automatic resume, then it asks. Finished cells are already saved. |
| Usage limit | **Limit reached** · Retry | Recognised from the error text **[A]** |
| Nothing to decide | **Done · 41 files · 0 decisions** | The relevant code and Send are ready. `Space` lists what was checked. |
| Too many trivial decisions | `⇧D` leaves the rest to Claude | Counted in section 14 |
| Storybook stops | **Preview · not running** | Last pictures stay. |
| App crashes | Same window, same cell | Leftover preview files are removed at launch if unchanged, or listed if you edited them. |
| A `claude` update breaks the format | **Claude Code 2.x not supported** · Copy | A short self-test runs after each version change. |

---

## 12. Security, privacy and accessibility

### 12.1 What a session can do

**The main threat is hostile text:** in a repo, a pasted issue, an image or a dependency. A session that reads it can call only the tools in section 9.3. It has no shell, no web access, and no way to write to an existing file.

| Threat | Defence | What remains |
| --- | --- | --- |
| Session reads outside the repo, or reads secrets | The app's own tools refuse the path, and hide credential patterns on read, paste, record and Send | A secret in an unusual form gets through |
| Hostile text shapes a cell, then the building agent | The whole ticket is visible before sending, Claude's words are tinted, marks survive, invisible characters are shown, designs go as pictures and words | You may not notice a plausible lie |
| Hostile sketch | No network, no stored data, navigation blocked. The app inspects the page from a separate script world and treats what it finds as untrusted. | WebKit flaws |
| Hostile preview | Component files only, no build-time file types such as `.css.ts`, imports limited to your components and to packages your stories already use. Source shown on first use. The app's web view can reach only your Storybook. | It runs in your Storybook. The import check lowers the risk but does not remove it. |
| Malicious git configuration | Fixed git arguments, with external diff and filter programs disabled | – |
| Another program calls the helper | Owner-only socket and one-time token | – |

Tool limits rest on Claude Code honouring its flags. The app checks the tool list each run reports and stops if it finds an extra one **[A]**. This is not an operating-system sandbox. Apple does not support `sandbox-exec` for third parties.

**First use in a repo** asks **Trust billing? Code goes to Anthropic.** This matters because `-p` skips Claude Code's own trust prompt.

### 12.2 Privacy

Code goes to Anthropic through your own account, as when you use Claude Code directly. The app connects to nothing except your local Storybook, and an automated test fails the build if it tries. It has no account, telemetry or crash upload. Tickets rely on FileVault for encryption. Deleting a ticket deletes its files. Claude Code keeps its own transcripts.

### 12.3 Who may install it, and when

| Gate | Needed first |
| --- | --- |
| **You** | Everything in 12.1 and 12.2, and S7 passed |
| **Up to ten people** | Written confirmation from Anthropic that this use is allowed. Signed and notarized builds, a published list of dependencies, a contact for reporting flaws, updates by notice and manual install. |
| **An organization** | Managed settings through device management: allowed repos, denied paths, previews on or off, retention. Forwarding of the activity log, which is already one JSON object per line. Signed automatic updates. An outside security review. |

We do not build for the third gate until an organization asks to pass it. The activity log and the single settings file are designed so that it needs additions, not changes.

### 12.4 Accessibility

This is tested at every build step, not at the end.

- The table is a real accessibility table with row and column headers. Each cell speaks its mark: "inferred, ledger outbox, line 15". Pattern lines in an excerpt are announced.
- **Focus never moves when content arrives.** One summary is spoken per row: "Redis restarts, 2 answers". A pick is confirmed: "Outbox table picked. Next, when do we give up?"
- `⌘+` and `⌘-` scale all text to 200% and beyond. When columns no longer fit, the table shows one option at a time.
- Every action has a key, including choosing elements and moving files. No default shortcut uses `⌃⌥`, which belongs to VoiceOver.
- Marks differ by shape and word, never only by colour or dimming.

---

## 13. Risks and spikes

| | Question | Pass | If it fails |
| --- | --- | --- | --- |
| **S1** | Can AppKit scroll a 12 × 4 table of code and pictures with two live web views, **and** can a daily VoiceOver user read, ask and pick in it unaided? | Both, within budget | Simplify cells. Any faster drawing method must keep the accessibility tree, or it is not an option. |
| **S2** | Does Claude find the decisions that matter? 20 past tickets from 3 repos, one of them over a million lines in several languages, judged by their authors. Plus 10 small bugs. | Finds 60% of the decisions that caused rework, under 25% trivial. Median Look times within budget. | From 40 to 60%: build steps 1 to 3 around options you bring yourself, and run the trial on that. Below 40%: **stop**. |
| **S3** | Do the flags work together: signed in, no built-in tools, no project settings, fork, prefilled link, `.groundwork/` read without a prompt? | All | Fresh sessions instead of forks. Copy instead of the link. |
| **S4** | Does Claude explore well with only our tools? Same questions as with its own. | Within 25% of the time, no worse in a blind comparison. 95% of anchors accepted in two tries. 90% of inferred cells hold up by hand. | Tune results and descriptions. As a last resort use built-in read tools with deny rules. That is a weaker boundary, and gate two in section 12.3 stays closed. |
| **S5** | Do overlay prototypes help? | In 8 of 10 pairs, an engineer says it helped the choice | Drop prototypes; compare options in the table |
| **S6** | Is grouping by job better than by file? 5 engineers, 4 pairs. | 4 of 5 name the core difference faster and correctly | Order files by importance |
| **S7** | Do hostile repos, issues, images and sketches fail? | No read outside the repos, no network request, no hidden text in a ticket. Rerun on each Claude Code version. | Fix before anyone else uses it |
| **S8** | Do previews look real? 3 repos with Storybook, 10 pairs, judged by designers. Includes styling tools that skip git-ignored files. | Mistaken for the shipped UI in 7 of 10 | Sketches only, labelled, and fine detail stays out of scope |

**Lasting risks**

- **Claude Code changes under us.** The docs say `--bare`, which cannot use a subscription, will become the default for `-p` one day. If subscription sign-in stops working there, exploring stops, and we have no good fallback.
- **Anthropic builds this.** We stay small, and hand off plain text that works with whatever they ship.
- **Confident and wrong.** Good presentation makes a wrong claim more persuasive. Marks and challenges help but do not remove this.

---

## 14. How we will know it works

Counts stay in a local file you can open and delete.

| Question | Measure | Good | Bad sign |
| --- | --- | --- | --- |
| Does it prevent surprises? | **Made without you** per ticket | Falls over ten tickets | Flat |
| Are decisions worth asking? | Share you made yourself | Over 60% | Under 40%: raise the bar |
| Do people think? | Picks made after opening a cell or asking a row | Over 60% | Most picks follow `R` within seconds |
| Is Claude honest? | Challenged cells that were wrong | Under 10% | Over 20% |

**The trial** runs after step 3, before prototypes and designs are built. Five engineers, from junior to principal, one of them a daily VoiceOver user, take ten real tickets each. Half go through Groundwork and half through plan mode. We report by ticket size:

- **Small bugs:** no more than one extra minute of human time.
- **Features:** at least 30% fewer review comments that reverse a decision, no more than 10% extra human time, and tokens reported for both.

If features miss that bar, we stop there.

---

## 15. Scope and build order

### 15.1 MVP

Each step is usable by itself. Sizes are relative. We give no dates before the spikes.

| Step | You can now | Size |
| --- | --- | --- |
| 0. S1 to S4, S7 | Know whether to continue | M |
| 1. Compare | Ask "this pattern or that one?" and get the table, spread, scenarios, marks, challenges, Explain, Activity | L |
| 2. Tickets | Panel, start from a session, ticket list, Ask someone, Send, Record, first run. **Daily use starts.** | M |
| 3. Check | Compare built with decided, on any branch. **The trial runs here.** | M |
| 4. Prototypes (S5, S6) | See where two ideas differ. Reuses change placing from step 3. | M |
| 5. Designs (S8) | Choose sketches or previews in every state | M |

### 15.2 Next, if the trial succeeds

1. **Past decisions as evidence.** "You chose the outbox in March" as a row.
2. **Measured evidence.** Claude proposes one command, you approve it, and its output fills a cell.
3. **Chosen MCP servers while exploring**, for schemas and tickets. This reopens the boundary in section 12.1, so it needs its own design.
4. **Previews beyond Storybook**, and slow replay of transitions.

### 15.3 Left out, and why

| Left out | Why |
| --- | --- |
| Editing or patching your files, even to try a prototype | It would put AI-written code in a checkout that other sessions share, and need a recovery system. Previews show real components without it. |
| Code editor, debugger, terminal, exact navigation | Your editor does these properly. `O` goes there. |
| Running or watching the build, PR review, CI, merging | Claude Desktop and your code host do this. |
| Worktrees, containers, dev servers | One stack fits in memory, and it is yours. |
| Chat | It would become the easy path, and the table would wither. |
| Editable spec, or splitting into tasks | A second source of truth would drift, and Claude Code plans its own steps well. |
| Freeform canvas and drawn diagrams | Arranging boxes is work, and a tidy drawing looks truer than it is. |
| Issue tracker sync, live sharing | Paste in, copy out and records cover it, with no accounts or network. |
| Other agents, other platforms, plugins, themes | Not needed to test the thesis |
| Codebase index | We add one only if S2 or S4 shows that search is the bottleneck. |

---

## 16. Open questions

1. Is seven open decisions the right limit? S2 will show the natural number.
2. Does hiding Claude's pick slow experienced users? If most press `R` at once, we show it.
3. Is Explain, without replies, enough for someone learning the codebase, or do they still leave for a browser?
4. How many of our users have Storybook running? If few do, item 4 in section 15.2 moves up.

---

## 17. Sources

Checked 2026-12-23. Other facts about Claude Code come from `CLAUDE-CODE-FACTS.md` and the CLI's own help (2.1.336). Facts about other products come from `BRIEF.md`.

1. Augment, Intent vs Conductor: https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators
2. Claude Code deep links: https://code.claude.com/docs/en/deep-links.md
3. gpui-wry README: https://docs.rs/crate/gpui-wry/0.5.0/source/README.md
4. GPUI accessibility, documented in a fork: https://docs.rs/crate/rgpui/0.2.2/source/src/_accessibility.rs. Upstream behaviour is not verified.
5. GPUI's own repository: https://zed.dev/blog/gpui-own-repository
6. CodeEditSourceEditor README: https://github.com/CodeEditApp/CodeEditSourceEditor
7. CLI reference, `--tools`, `--setting-sources`: https://code.claude.com/docs/en/cli-reference.md
8. Hooks, including managed hooks: https://code.claude.com/docs/en/hooks.md
