# Groundwork: product and engineering plan, v4

*A working name, without a trademark search. It avoids "Claude Code", as Anthropic's terms require.*

**[A]** marks an assumption we have not verified. **[T]** marks a target we chose, not a measurement. Bracketed numbers refer to section 16. All code, names and figures in the examples are invented. The MVP is steps 1 and 2 in section 15. Headings mark what comes later.

---

## 1. The thesis

Every prompt leaves decisions unmade. The agent makes them for you, silently, and you find out in code review, when changing your mind is expensive.

**Groundwork finds those decisions before the build and puts each one in front of you as something you can look at and pick.** The ticket is your request plus the decisions.

The object at the center is the **decision**, shown as a **table**:

- **Columns are options.** Usually two or three. One can be "Today", meaning how the code works now.
- **Rows are questions.** "Where do we already do this?" "What would the table look like?" "What happens if it arrives twice?"
- **Cells are evidence:** real code from your repo, a proposed schema or interface, a design, or a short statement of at most 140 characters.

There are two gestures. **Ask a question and you get a row**, answered for every option. **Pick a column and the decision is made.**

### 1.1 Why it is not something that already exists

- **Not a prompt or plan mode.** Either can ask you questions. Neither checks its own quotes against the disk, or keeps your decisions to check the result against.
- **Not a chat window.** An answer scrolls away and covers one option.
- **Not a markdown spec generator.** You pick between things you can see, then read one screen.
- **Not a parallel-agent runner.** Agents run only to inform a choice. Claude Code builds the real thing, where you already use it.

### 1.2 One layout for every job

The same table compares patterns, system designs and possible causes of a bug. Later steps reuse it: decided against built (section 7), two prototypes (section 4.2), and UI designs in each of their states (section 4.3).

### 1.3 Principles

1. **You can always send.** An open decision never blocks. The ticket says plainly that you did not decide it.
2. **The app shows code; the model only points at it.** Excerpts are read from disk.
3. **Every statement says who made it**: a file, Claude, you or a colleague. This holds on every screen and in the sent ticket.
4. **Nothing you decided changes unless you change it.** The nearest competitor's spec can update itself to match a wrong implementation [1]. Groundwork reports the mismatch.
5. **It never changes a file of yours or starts your stack.** No git worktrees, containers or dev servers. Its only footprint in a repo is one folder, `.groundwork/`, which holds its own `.gitignore` (section 6.2).

---

## 2. Effort in proportion

The number of decisions sets the amount of ceremony.

### 2.1 What counts as a decision

Claude proposes a decision only if at least two options are reasonable **in this repo**, the difference would be noticed by a user, an operator or the next engineer, and nothing in the repo already settles it.

| State | Meaning |
| --- | --- |
| **Open** | Yours to make. At most seven, costliest to reverse first. If you asked someone, their name is on it. |
| **Made** | You picked. |
| **Left to Claude** | You passed on it, or it fell below the limit of seven. |
| **Follows the repo** | A convention or `CLAUDE.md` settles it. The code or rule is attached. The builder is told to follow it, not to choose. |

The last two are folded to a count. You can open any of them and decide it yourself.

A decision can depend on others ("which queue?" depends on "use a queue?"). It opens once they are made. If you change a parent, its children keep their picks and are marked **Recheck**.

### 2.2 What this means by size

- **A fix you know, or a bug you would chase in an open terminal:** skip the app. A session that finds the bug can fix it in one go.
- **A small change, with nothing open in that repo:** hotkey, type, `⌘⏎`.
- **A bug with several possible causes:** the causes become columns.
- **A feature or subsystem:** two to seven decisions, from 5 minutes **[T]** to several sittings.

---

## 3. The screens

There is one window and one global panel.

| Key | Action |
| --- | --- |
| Arrows, `Space`, `Esc` | Move, open, close |
| `/` | Ask |
| `1` to `4`, `0` | Pick, or leave it to Claude |
| `[` `]` | Previous, next decision |
| `⌘⏎` | Send |
| `⌘Z`, `⌘.`, `⌫` | Undo anything, stop what is running, remove |
| `⌘K` | Everything else: type a few letters. Shortcuts such as `⌘O` and `⌘L` are listed there and can be changed. |

The usual actions are also buttons on whatever is selected. There are no letter keys. One setting turns off the unmodified keys except arrows, `Space` and `Esc`: picks become `⌘1` to `⌘4`, and the rest go through `⌘K`.

### 3.1 New (global panel)

```
┌──────────────────────────────────────────────────────────┐
│ billing ▾  +                                             │
│ Retry failed webhook deliveries. Right now we drop them. │
│                                         Look ⏎  Send ⌘⏎  │
└──────────────────────────────────────────────────────────┘
```

You choose the hotkey at first run. Paste text or images. **Look** opens a ticket and finds decisions. **Send** opens Claude Code with exactly the text in the field, or shows the Send screen (section 6) for images or long text. `+` adds more repos to read. A repo whose last fetch is over a week old shows its age: **ledger · 3 months**.

**From a Claude Code session you are already in**, say "open those two in Groundwork". A tool you add to Claude Code once creates a ticket with the options as columns, the code locations that session found, and the constraints you gave it, as request text you can edit. In a shell, `groundwork "…"` does the same for the current directory. The ticket waits for your `⏎`.

### 3.2 Ticket (the main screen)

```
┌────────────────────┬────────────────────────────────────────────────────────────────────┐
│ Retry failed       │ Where do retries live?                  Ask someone · Claude's pick │
│ webhook deliveries ├──────────────┬──────────────────────────┬──────────────────────────┤
│                    │              │ 1  Job retries           │ 2  Outbox table        + │
│ Looking · 41 files ├──────────────┼──────────────────────────┼──────────────────────────┤
│                    │ In billing   │  retry_on Timeout,       │  scope :due, -> {        │
│ Open 3             │              │    attempts: 5           │    where(sent_at: nil)   │
│ ▸ Where do retries │              │ email_job.rb:12       +2 │ ledger_outbox.rb:8    +1 │
│   live?            ├──────────────┼──────────────────────────┼──────────────────────────┤
│   When do we give  │ For          │ Nothing to build.        │ Attempts can be queried. │
│   up?              │              │ Claude · cites           │ Claude · cites           │
│   Who sees         │              │   email_job.rb:12        │   ledger_outbox.rb:8     │
│   failures?        ├──────────────┼──────────────────────────┼──────────────────────────┤
│     Priti · 4 days │ Against      │ Queued retries are lost  │ A table and a poller to  │
│ Made 1             │              │ if Redis restarts.       │ look after.              │
│ Left to Claude 1   │              │ Claude · no code         │ Claude · proposed        │
│ Follows the repo 3 ├──────────────┼──────────────────────────┼──────────────────────────┤
│                    │ Touches      │ 1 file                   │ 1 file, 1 new table      │
│                    │              │ Claude · cites deliver.rb│ Claude · proposed        │
│                    ├──────────────┴──────────────────────────┴──────────────────────────┤
│ + Decision    Send │ Ask                                                              / │
└────────────────────┴────────────────────────────────────────────────────────────────────┘
```

**The last line of a cell says who is speaking.** The app fills it in by rule:

| Last line | Meaning |
| --- | --- |
| A file and line, alone | You are looking at the code itself. |
| **Claude · cites** a file | Claude concluded this and points to code the app has found there. Citing is not proving. |
| **Claude · proposed** | Claude describes something that does not exist yet. |
| **Claude · no code** | A statement about today's system with nothing in the repo behind it. |
| **You**, or a colleague's name | A person wrote it. |

**Every table starts with rows:**

| Decision about | Starting rows |
| --- | --- |
| Any choice | **In** your repo, **For**, **Against**, **Touches** (existing files the app has confirmed, and new parts) |
| Stored data or a contract | Also **Shape**, **Old and new running together**, **Rolling back** (section 3.4) |
| The cause of a bug | **In** your repo, **For**, **Against**, **What the logs would show** |
| A design | Its states |

**Status** at the top left reads **Looking · 41 files**, then **Done · 58 files · 3 decisions**, or **Stopped**. A Look stops by itself after three minutes and offers **Continue**. It opens **Activity**: every file read, search run and quote rejected, live, with tokens used and the exact command line.

**Claude's pick stays hidden** until you press its button or make your own. It names the option and the one row that decides it. When you pick first, you are told whether Claude agreed. A recommendation shown first gets followed unread.

**Your reason is yours.** After a pick, the header shows **Why**. Choose the row that decided it, type a line, or leave it empty. The app never presents Claude's reason as yours.

**Ask** makes a row. Whatever is selected goes with the question. `+` adds an option, from text or a pasted image.

**Actions on a selection:**

- **Explain** a word, some lines or a cell in plain language, using your code. It opens as a side note, without replies. You can explain a word inside the note, and go back.
- **Correct** or **Disprove** a statement of Claude's (section 5.3).
- **Write** the cell yourself. Your words or image stay as entered, and later answers use them.
- **Open in editor** (`⌘O`) at that line, in the right project: IntelliJ, VS Code, Cursor, Zed or Xcode.
- **Move to new ticket**, on a decision. The old one lists it under "Not in this ticket".
- **Copy**, for a cell or the whole table.

After a pick, the chosen column widens, the others fold, and focus goes to the next open decision. The motion takes 180 ms, can be interrupted, and is off under Reduce Motion.

### 3.3 Spread (`Space` on a code cell)

This is the "five files, neatly arranged" screen.

```
┌─ In billing ─────────────────────────────────────────────────────────────── Esc ─┐
│ 1  Job retries                          │ 2  Outbox table                        │
│    3 shown · 0 added in 12 months       │    2 shown · 2 added in 12 months      │
│ ┌ email_job.rb ──────────── 12–31 ┐     │ ┌ ledger_outbox.rb ───────── 8–44 ┐    │
│ │ class EmailJob                  │     │ │ class LedgerOutbox              │    │
│ │▌  retry_on Net::Timeout,        │     │ │▌  scope :due, -> {              │    │
│ │▌    wait: :exponential,         │     │ │▌    where(sent_at: nil)         │    │
│ └─────────────────────────────────┘     │ └─────────────────────────────────┘    │
│ ┌ sync_crm_job.rb ────────── 5–19 ┐     │ ┌ audit_outbox.rb ───────── 10–38 ┐    │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- Lines that make up the pattern carry a bar. The rest is dimmed, unless Increase Contrast is on.
- **Added in 12 months** counts when each use was introduced, from git history, ignoring commits that touch over 100 files. It hints at which pattern is being retired.
- Excerpts are cut to the enclosing function or class with Tree-sitter (a source-code parser). Near repeats fold with a count.

### 3.4 Shape and scenarios, for system decisions

**Shape** shows what each option would create: a table, an API payload, an event or an interface, in the language it would be written in.

```
│ What is one record? │ 1  A delivery                 │ 2  An attempt                 │
├─────────────────────┼───────────────────────────────┼───────────────────────────────┤
│ Shape               │ webhook_outbox                │ webhook_attempts              │
│                     │   id          uuid            │   id          uuid            │
│                     │   event_id    uuid unique     │   event_id    uuid            │
│                     │ ▌ attempts    int             │ ▌ number      int             │
│                     │ ▌ last_error  text            │ ▌ error       text            │
│                     │   next_at     timestamptz     │   next_at     timestamptz     │
│                     │ Claude · proposed             │ Claude · proposed             │
├─────────────────────┼───────────────────────────────┼───────────────────────────────┤
│ What did attempt 2  │ Lost. Only the last error is  │ Its own row.                  │
│ say?                │ kept. Claude · proposed       │ Claude · proposed             │
```

- A shape holds up to 40 lines, and lines that differ between options carry a bar. Method bodies are not allowed. This is the outline, not the code.
- If it changes something that exists, the current definition is read from disk and the change is drawn on top of it.
- **Write** edits it in place, and it becomes yours. The other rows then offer **Refresh**, because they answered for the old shape.
- The chosen shape goes into the ticket in full. Unless you wrote it, it is labelled **[Claude, proposed]**.

**A row can be a scenario.** Type "the worker dies halfway" and each option answers. `Space` shows the steps side by side:

```
│ 1  Job retries                          │ 2  Outbox table                         │
│ Claude's steps                          │ Claude's steps                          │
│ 1 Invoice is settled   cites billing:88 │ 1 Invoice is settled  cites billing:88  │
│ 2 Job is queued        cites deliver:31 │ 2 Row is saved with it       proposed   │
│ 3 Worker dies          given            │ 3 Worker dies                given      │
│ Delivery is lost       cites deliver:31 │ Next run picks it up         proposed   │
```

**Given** is what you typed, so it needs no evidence. **Proposed** steps do not exist yet. Every other step is a claim about today's code. **If one of those cites nothing, the outcome reads "no code" too.** An outcome that depends on proposed steps reads "proposed".

**Must hold** on any row puts it in the ticket as a requirement.

### 3.5 People and tickets

**Ask someone.** Type a name. The app copies a short question with its options, ready for Slack. The decision stays open with the name and its age: **Priti · 4 days**. Paste the reply, and it becomes a row under Priti's name. You still make the pick. An objection goes in the same way.

**Sources.** Paste a library's docs or an RFC as text. Claude can cite it by name and line, checked in the same way as code. The app does not browse the web.

**Tickets** (`⌘L`) are grouped by what needs you: **Recheck**, **Open**, **Sent**, **Done**, each with a count. A row shows who you are waiting for and for how long. A ticket counts as sent after **Claude Code**, **Copy ticket** or **Export**. If you edit it later it shows **Changed since sent · 1**, and **Copy changes** gives only the difference.

**Export** saves a folder: a Markdown record with every table, option and reason, the ticket text for a colleague's own agent, and pictures. It is a dated snapshot, and shows its excerpt count before saving.

### 3.6 First run

The app opens on a finished sample ticket, stored in the app, with no Claude call. You open some code, ask a prepared question, disprove a wrong statement of Claude's, and pick. Then **Choose a repo**.

---

## 4. Prototypes and designs (steps 4 and 5)

### 4.1 Prototypes without a worktree or a second stack

**Prototype** on a decision builds two options as patches, in parallel, while you work on other decisions. The button shows the usual cost: **Prototype · ~180k tokens**.

Claude is told to stub whatever does not differ, write no tests, and stay under about 300 changed lines **[T]**. Its edits go to an **overlay**: only the changed files, kept in the app's own storage. The app supplies every read (section 9.3), so the session sees its own edits laid over your checkout, which never changes. Overlay text is never accepted as evidence of what your repo contains.

A prototype has not been compiled or run, and its header says **Not run**. **Copy patch** lets you try one yourself. Prototypes are not sent to the building agent.

### 4.2 Where they differ

A diff grouped by file hides the choice when two ideas spread the same job over different files. Groundwork groups by **what the code does**.

```
┌─ Where do retries live? ─────────────────────────────────── 34 of 34 changes placed ┐
│                     │ A Job retries · Not run    │ B Outbox table · Not run         │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ Core                │ 1 file ████                │ 3 files ██ ███ █                 │
│ Decides whether to  │ webhook_job.rb             │ webhook_outbox.rb                │
│ try again           │                            │ flush_outbox.rb, delivery_policy │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ Core                │ –                          │ 2 files ████                     │
│ Remembers attempts  │ Redis, already there       │ migration, webhook_outbox.rb     │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ Sends the request   │ 1 file █                   │ 1 file █                         │
├─────────────────────┴────────────────────────────┴──────────────────────────────────┤
│ ▸ Same in both                 4 files                                               │
│ ▸ Boilerplate                  3 files                                               │
│ Grouped by Claude                                                                    │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

`Space` opens the changes for one job side by side, whatever files they are in.

**The grouping is checked.** The app splits both patches into changes. Only identical ones are **Same in both**. Claude assigns the rest to jobs. The app confirms that every change is placed exactly once and shows the count. Anything left over appears first, as **Unsorted**.

### 4.3 Designs, for UI decisions

Columns are designs and rows are **states**: empty, typical, many, failed. `+` suggests **Narrow**, **Dark**, **Keyboard** and **Large text**. The header says what a design is made of:

- **Storybook · DataTable · 2 changed.** If your Storybook (a tool that shows UI components on their own) is running, an option can be one of your existing stories, with different properties and styles applied in the app's own web view [9]. **Claude supplies values, not code, and nothing is written to your repo.** You can paste sample data. A state that nothing can produce reads **No story**. If a story needs an outside address, such as a web font, the header adds **Blocked 2** · **Allow**.
- **Sketch.** For anything that does not exist yet, plain HTML and CSS, one page per state, with scripts off. It shows layout, not fine detail or behaviour.

In the table a design is a scaled picture. `Space` opens it live, at actual size.

- **Keys belong to the design while focus is inside it.** The app keeps only its `⌘` shortcuts and `⌥⌘` with an arrow: left and right switch options in place, and up leaves.
- **What differs** is a list computed from the two pages: "Header 44 → 56 px", "Focus order: Archive before rows". If they have little in common it says **Different structure** and lists the elements of each.
- **Nudge.** Choose an element from the list or by clicking with `⌥`. Focus moves to its spacing, size and colour, and arrow keys change them at once, without Claude. This affects every matching element in that design. It uses your design tokens and never redefines one.

---

## 5. Truth

### 5.1 How a claim is tied to code

Claude submits code as an **anchor**: repo, path, line range and the exact text it believes is there. The app reads the file and compares. On a match the excerpt appears, read from the file. On a mismatch the tool returns the real text and Claude tries again. After three failures the cell reads **Claude · no code**.

Searches are the app's own work, so "Not found in billing, ledger" names the repos and lists the searches under `Space`. Code in a library reads **Not in repo**.

An anchor proves the code exists in your checkout. It does not prove that Claude read it correctly, found every example, or saw what runs in production.

### 5.2 When Claude is unsure

If the options are close, Claude can decline to pick. The cause of a bug is sent as a likely cause, never as a decision.

### 5.3 When Claude is wrong

- **Correct:** say what is wrong. The cell is redone, and your correction goes into the ticket.
- **Disprove:** a fresh session gets only the claim and tries to refute it from the code. The cell then reads **Held up** or **Disputed**, with the contrary code beside it.

If the row behind a decision, yours or Claude's, is corrected, disputed or overwritten, the decision is marked **Recheck**.

### 5.4 When the code moves

The app looks for a ticket's anchors again, and reruns its searches, when you open the ticket and before you send it. Tickets that are not Done are also checked in the background, at most once an hour. This uses no model and includes uncommitted edits.

| Found | Shown |
| --- | --- |
| Same text, even if it moved | Nothing |
| Text changed or gone | **Changed** or **Gone**, with the branch name, before and after |
| A search has new matches | **1 new match**, with the excerpt |

The app cannot know whether a new match is another use of the pattern. Affected decisions are marked **Recheck**. While tickets are still being checked, the list says so: **Recheck 2 · checking 6**. Your pick stays, and Claude runs only when you press **Refresh**.

---

## 6. The handoff

### 6.1 What you see: `⌘⏎`

```
┌─ Send ────────────────────────────────────────────────────────── 3.1k characters ─┐
│ Retry failed webhook deliveries.                                                  │
│ DECIDED                                                                           │
│ 1. Retries live in an outbox table, not job retries.                              │
│    Why: the failures page needs to query attempts. [you]                          │
│    Like: billing/app/models/ledger_outbox.rb:8-44                                 │
│ 2. One record is an attempt. Why: not given.                                      │
│    webhook_attempts: id uuid, event_id uuid, attempt_no int, error text,          │
│    next_at timestamptz [you]                                                      │
│ 3. Give up after 24 hours, then mark the endpoint failing. Why: not given.        │
│ ASK FIRST. Do the rest, and stop before this.                                     │
│ 4. Who sees failures? Asked Priti. Also decides: alert wording, page access.      │
│ YOUR CHOICE. Say what you chose.                                                  │
│ 5. Batch size. Still open. Suggested: 100. [Claude, no code]                      │
│ FOLLOW THE REPO                                                                   │
│ 6. Exponential backoff. [Claude, cites billing/app/jobs/email_job.rb:14]          │
│ MUST HOLD                                                                         │
│ a. The same event arriving twice is delivered once.                               │
│ NOT IN THIS TICKET                                                                │
│ Manual resend button.                                                             │
│ When you finish, list every decision you made that is not above.                  │
├───────────────────────────────────────────────────────────────────────────────────┤
│ + Note                                        Copy ticket ⌘C      Claude Code ⌘⏎  │
└───────────────────────────────────────────────────────────────────────────────────┘
```

**This is everything the building agent receives.** A template arranges it, and Claude's words keep Claude's name.

**What you left undecided goes one of two ways.** If you asked someone, the builder stops before it, and the questions that depend on it are named. Otherwise the builder chooses and reports. Decisions you never made are marked **Still open** and listed first. Only here is Claude's suggestion shown unasked. One press moves a line to the other group.

`⌫` strikes a line, **Why** can be filled in here, and **Note** adds your own words.

**For a bug**, the ticket begins: "LIKELY CAUSE. Confirm it first, with a failing test."

Pictures you pasted are attached. From step 5, chosen designs are sent as pictures plus the words you already saw: what differs, and for Storybook designs the component and every changed value ("DataTable row padding: `space-3` → `space-2`"). HTML is never sent. Text too faint to read is flagged.

### 6.2 How it gets there

- **Claude Code** opens in iTerm2, Ghostty, kitty, Alacritty, WezTerm or Terminal, whichever you last used it in, through the documented `claude-cli://` link [2]. The text is filled in and not submitted. You press Enter. The link works only after you have sent a message in an interactive session once, so the app looks for its handler and otherwise offers **Copy ticket**.
- The link holds 5,000 characters [2]. Longer tickets and pictures go in `.groundwork/` in the repo, and the prompt points there. The folder contains its own `.gitignore`, so git skips it. If `.groundwork` is a symlink or is already tracked by git, the app refuses to write and offers **Copy ticket**. Files are removed when the ticket is done.

With several repos, Claude Code opens in the first. The build starts in a **fresh session**, because the exploring one is full of rejected ideas.

---

## 7. Checking the result (step 3)

**Check** a ticket against a branch, or against your uncommitted changes. Nothing is checked out. An unmerged branch is compared from where it left main. Work already on main is compared from the commit recorded when you sent the ticket. You choose a branch per repo.

```
┌─ Check ──────────────────────────────────────── main..retry-webhooks · 41 of 41 changes placed ┐
│                          │ Decided                    │ Built                                  │
│ Broken                   │ 24 hours, then failing     │ 10 attempts, about 17 hours            │
│ Give up after            │                            │ Claude · cites delivery_policy.rb:12   │
│ Unclear                  │ Loses nothing              │ No test found                          │
│ Worker dies halfway      │                            │                                        │
│ Kept                     │ An attempt                 │ webhook_attempts, same 5 fields        │
│ What is one record?      │                            │ Claude · cites create_attempts.rb:4    │
├─ Made without you 2 ─────┴────────────────────────────┴────────────────────────────────────────┤
│ Payload is stored in plain text            Elsewhere: encrypted                                │
│ Claude · cites create_attempts.rb:9        Claude · cites audit_outbox.rb:14 +2                │
│ Rows are deleted after 7 days              Elsewhere: not found                                │
│ Claude · cites prune_outbox_job.rb:4                                                           │
├────────────────────────────────────────────────────────────────────────────────────────────────┤
│ ▸ Not this ticket 3                                          Accept · Send back · Copy         │
└────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Kept** and **Broken** must cite changed code. Otherwise it is **Unclear**.
- **Made without you** lists decisions the builder took that you never saw, with what the repo does elsewhere.
- **Accept** changes your decision to match. **Send back** starts a follow-up prompt. **Copy** gives the same text for a teammate's pull request.
- Must-holds show the covering test or **No test found**. The app does not run tests, so it says **Test found**, never "passed".
- For a design, the chosen picture sits beside the built one, from Storybook or pasted in, with What differs where both are live. **You** mark it Kept or Broken.
- `⌫` moves a file to **Not this ticket**. `Space` shows the branch's version of a file. **Open in editor** is off where your checkout differs.

Check works on any ticket, including one that is only a pasted plan. A fresh session does the checking.

---

## 8. Three walkthroughs

### 8.1 A bug with an unclear cause

1. Hotkey. "Invoices sometimes get a duplicate line after a retry", with a stack trace. `⏎`.
2. **Done · 31 files · 1 decision**: "What is the cause?" The columns are **No idempotency key**, **Commit after the call** and **Listener registered twice**.
3. **What the logs would show** separates them. The logs have two different request IDs. You **Write** that in the cell. It rules out the third.
4. **Disprove**, on the second. **Disputed**: the transaction wraps the call. `1`.
5. `⌘O` opens IntelliJ at the line and you fix it yourself. Or `⌘⏎`, and the ticket asks for a failing test that confirms the likely cause.

### 8.2 A system decision

1. In your terminal, Claude has just suggested two ways to retry webhooks. "Open those two in Groundwork." The ticket appears with both columns. `⏎`.
2. `Space` on **In billing**. Three files use job retries, none added in 12 months. Two use an outbox table, both recent. You did not know about `audit_outbox.rb`.
3. **Against** says that queued retries are lost if Redis restarts, with no code. **Correct**: "We fsync every second." The cell is redone: "Up to a second is lost."
4. That makes it closer. **For** says that an outbox can be queried. `2`. You type your reason: "The failures page needs to query attempts." Claude agreed, because of a different row.
5. That pick opens a new decision: **What is one record?** **Shape** shows a delivery with a counter beside a row for each attempt. You ask "What did attempt 2 say?" The counter cannot answer. `2`.
6. You **Write** in the shape and rename `number` to `attempt_no`. You **Refresh** the other rows.
7. You settle **When do we give up?**, ask Priti **Who sees failures?**, and mark "arrives twice" and "worker dies halfway" as Must hold. `⌘⏎`, read one screen, `⌘⏎`, Enter.

From step 3, **Check** shows that the builder deletes rows after seven days, which you accept, and stores payloads in plain text, which you send back. From step 4, **Prototype** at point 4 builds both, and **Where they differ** shows one file against three.

### 8.3 A UI decision (step 5)

1. "The invoice list is too tall. Also let people archive several at once." Two decisions, and Storybook is running.
2. **How dense are the rows?** has two options made from your own `DataTable` story. `Space`, then `⌥⌘→` back and forth. "Row 48 → 36 px" is too tight, so you nudge its padding until 40 looks right. `2`.
3. **How does selection work?** needs parts that do not exist, so it has three sketches. The **Many** row settles one: the per-row menu needs 500 clicks. You pick the header bar. A sketch cannot prove keyboard behaviour, so you mark "focus goes from the bar to the rows" as Must hold.

---

## 9. Architecture

### 9.1 Stack: Swift, AppKit first

| | AppKit + SwiftUI (chosen) | Rust, GPUI + gpui-kit | Tauri or Electron |
| --- | --- | --- | --- |
| Web content inside a scrolling table | Workable. The app must forward scroll events [10]. | Weak. The available crate is experimental and draws over everything in its bounds [3]. | Native |
| Accessibility | Mature APIs, but a custom table needs its own work | No official statement found on VoiceOver quality [4] | Mature |
| Speed | High if the table avoids SwiftUI | Highest | Adequate, more memory |
| API stability | High | None promised [5] | High |
| Platforms | macOS only | macOS, Windows, Linux, web | All |

**The first row decides it**, because designs will sit in the same grid as code. Without designs, GPUI would win. AppKit and WebKit already composite on the GPU, so we write no Metal unless S1 misses its budget.

**Weaknesses we accept.** A port means rewriting the interface. SwiftUI is limited to the panel and settings. The closest ready-made code view says it is not ready for production [6], so we build a small read-only one on `NSTextView`.

### 9.2 Processes

The app does all reading, searching, checking and storing. It starts `claude` processes to explore, prototype and check. Each starts `groundwork-mcp`, a small helper that passes tool calls to the app over a local socket. At most three `claude` processes run at once, and one place is kept free for questions you ask. Further work queues visibly.

### 9.3 Driving Claude Code

The app runs your own installed, unmodified, signed-in `claude`. It never sees credentials.

```
CLAUDE_CODE_DISABLE_CLAUDE_MDS=1  CLAUDE_CODE_DISABLE_ARTIFACT=1
claude -p --input-format stream-json --output-format stream-json --verbose
  --tools ""  --permission-mode dontAsk  --allowedTools "mcp__groundwork__*"
  --strict-mcp-config --mcp-config <file>
  --setting-sources user --settings '{"disableAllHooks": true}'
  --append-system-prompt-file <file>

new       --session-id <uuid>
continue  --resume <id>
fork      --resume <id> --fork-session --session-id <new uuid>
```

**Claude Code's own tools are off** [7], apart from `EndConversation`, which cannot be removed and only ends the session. Claude can act only through tools the app provides over MCP (Model Context Protocol, the documented way to add tools).

| Tool | What the app does |
| --- | --- |
| `read`, `search`, `list` | Resolves the path, including symlinks. Refuses anything outside the ticket's repos and anything your deny rules or the secret-file list cover. Hides strings that look like credentials. Reads overlays for prototypes and git branches for Check. |
| `history` | Fixed read-only git queries: log, blame, dates |
| `propose_decision`, `add_option`, `fill_cell`, `suggest` | Checks anchors, enforces the length limits, fills in who is speaking |
| `edit_overlay`, `write_design`, `place_change` | Writes only inside the ticket's folder in the app's own storage |

**One path and secret policy covers every tool and the app's own writes**, including old commits, branches and files that `CLAUDE.md` imports. Every call is recorded in one log, which Activity shows.

- **Project settings are not loaded.** A repo cannot add hooks, servers, environment variables or allow rules to these runs.
- **Instructions come from the app.** Claude Code's own loading of memory files is switched off, so nothing arrives twice or bypasses the policy. The app puts your `CLAUDE.md`, the repo's, its rules, `AGENTS.md` and any managed file in the system prompt. Nested ones come with the first read in their folder. A continued or forked session keeps its recorded system prompt, so prototype instructions go in a message.
- **Your skills** are listed for Claude to read as text. Your other MCP servers and hooks are off, and Activity lists what is off. Hooks from an organization's managed settings still run [8].
- **Processes.** The app runs the binary directly, not through a shell, with a short allowlist of variables. Opening the panel starts one idle process, kept for ten minutes. The model is your default, or one you set.
- **Not used:** transcript files, the undocumented control protocol, and `--bare`, which ignores subscription sign-in.

### 9.4 Data

One folder per ticket in `~/Library/Application Support/Groundwork/`, as plain JSON written atomically after each change. There is no database.

```
Ticket    id, repos[] {path, commit, fetchedAt}, request, images[], sources[] {name, text},
          notInTicket[], note, usage, sessionId, done, sent {text, at, via, commits[]}?
Decision  id, title, about: choice|contract|cause|design, state: open|made|left|follows,
          asked {name, at}?, options[], rows[], picked?, reason {row | text}?,
          suggested {option, row}?, dependsOn[], recheck?
Option    id, name, image?, prototype {files[], changes[] {job, core}}?,
          design {pages by state | story, properties, styles}?
Row       id, question, kind: code|text|touches|shape|scenario|state|job, mustHold
Cell      option, row, by: file|claude|person, name?, basis: cites|proposed|none?,
          text? or shape? or steps[]?, anchors[], challenge: held|disputed?, stale
Step      text, basis: given|proposed|cites|none, anchors[]
Anchor    repo or source, path, lines, text, commit, status: ok|changed|gone
Search    query, repos[], matches[]
Check     range by repo, results[] {decision or mustHold, verdict: kept|broken|unclear,
          anchors[]}, madeWithoutYou[] {text, anchors[], elsewhere[]}, notThisTicket[]
Activity  append-only log of tool calls, text sent, approvals
Settings  one file: trusted repos, shortcuts, editor, model, Storybook address and allowed hosts
```

The ticket is the source of truth and a Claude session is a cache. If continuing fails, a new session starts from the ticket. The activity log is kept for 90 days, or until you delete the ticket.

---

## 10. Performance budgets

Measured on an M5 with 32 GB using `os_signpost`, by an automated run on a ticket of 7 decisions × 4 options × 12 rows, once with VoiceOver on. A regression over 10% fails the build. All are targets **[T]**.

| The app | Budget |
| --- | --- |
| Cold launch to usable window | 500 ms |
| Key press to result | 50 ms |
| Scrolling, 99th percentile frame | 16 ms, aiming for 8.3 at 120 Hz |
| Recheck 100 anchors and 30 searches | 1 s in a 50,000-file repo, 5 s in 6 million lines, in the background |
| Memory: the app, and all `claude` processes | 300 MB, and 2 GB |

| Waiting on Claude | Median | 90th percentile |
| --- | --- | --- |
| First decision | 20 s | 45 s |
| Look finished: bug, feature | 45 s, 90 s | 90 s, 3 min, then it stops |
| New row answered | 15 s | 30 s |

S2 and S3 will measure what waiting really costs. Nothing blocks meanwhile.

---

## 11. Failure and recovery

| What happens | What you see | What the app does |
| --- | --- | --- |
| `claude` missing or signed out | **Claude Code not found** · Choose / **Signed out** · Open Terminal | Existing tickets stay usable. |
| Network drops | **Offline · 2 queued** | Questions run by themselves when the network returns. Everything else still works. |
| Session dies | **Stopped** · Resume | One automatic resume, then it asks. Finished cells are already saved. |
| Usage limit | **Limit reached · 14:20** · Retry | Read from `rate_limit_event`, with its reset time [11]. |
| `claude` changes its format | **Claude Code 2.x not supported** · Copy ticket | A self-test runs after each version change. |

---

## 12. Security, privacy and accessibility

### 12.1 What a session can do

**The main threat is hostile text** in a repo, a pasted issue or an image. A session that reads it has no shell, no web access, and no way to write to your repo.

| Threat | Defence | What remains |
| --- | --- | --- |
| Session reads outside the repo, or reads secrets | The app's own tools refuse the path, and hide credential patterns on read, paste, export and Send | A secret in an unusual form gets through |
| Hostile text shapes a cell, then the building agent | The whole ticket is visible before sending, Claude's words carry Claude's name, invisible characters and faint text are shown | You may not notice a plausible lie |
| Repo plants `.groundwork`, or a hostile git configuration | Symlinked or tracked folders are refused. Git runs with fixed arguments and no external programs. | – |
| Another program calls the helper | Owner-only socket. Each run has its own token. The tool you add to Claude Code can only create a ticket that waits for you. | Unwanted tickets |
| Hostile design (step 5) | Sketches: scripts, network and navigation off. Storybook: values go in as data, styles that load a resource are dropped, and saving, live updates and outside addresses are blocked. | A component that renders a property as HTML or a link, and any backend that Storybook proxies. S8 tests both. |

Tool limits rest on Claude Code honouring its flags. The app compares the tool list each run reports with the expected one and stops on any difference **[A]**. This is not an operating-system sandbox.

The app never continues an exploring session in a terminal, because that session may have read hostile text and would gain a shell.

**First use in a repo** asks **billing → Anthropic** · **Trust**, because `-p` skips Claude Code's own prompt.

### 12.2 Privacy

Code goes to Anthropic through your own account, as in Claude Code itself. The app has no account or telemetry, and connects to nothing except, from step 5, your local Storybook and addresses you allow for it. An automated test checks this. Tickets rely on FileVault for encryption. Deleting a ticket deletes its files and log, but Claude Code keeps its own transcripts.

### 12.3 Who may install it, and when

| Gate | Needed first |
| --- | --- |
| **You** | S7 passed on the real app |
| **Up to ten people** | Written confirmation from Anthropic that this use is allowed, requested in step 0. Signed and notarized builds, a dependency list, a contact for reporting flaws, updates by notice. |
| **An organization** | Central settings, log forwarding, signed automatic updates, an outside security review. Not built until an organization asks. |

### 12.4 Accessibility

This is tested at every build step.

- The table is a real table to VoiceOver, with row and column headers. Each cell says who is speaking: "Claude, cites ledger outbox, line 15". Lines that carry a bar are announced.
- **Focus never moves when content arrives.** One summary is spoken per row: "Redis restarts, 2 answers". Done, Stopped and each nudged value are spoken. After a pick you hear the pick, whether Claude agreed, and the next decision.
- `⌘+` and `⌘-` scale text and pictures to 200% and beyond, and `⌘0` resets. When columns no longer fit, every table shows one column at a time.
- Every action is reachable from the keyboard. No default shortcut uses `⌃⌥`, which belongs to VoiceOver. Nothing is conveyed only by colour, dimming or shape.

---

## 13. Risks and spikes

| | Question | Pass | If it fails |
| --- | --- | --- | --- |
| **S2** | Does Claude find the decisions that matter? First 10 of your own past tickets, with no app. Then 20 from 3 repos, including a contract change across repos and a very large codebase. Plus 10 bugs. | Finds 60% of the decisions that caused rework, and more than plan mode does. Under 25% trivial. The true cause is among the columns for 7 of 10 bugs. Median times within budget. | 40 to 60%: build around options you bring yourself. Below 40%: **stop**. Bugs below 7 of 10: drop causes. Bugs go to the terminal. |
| **S3** | Do the launch lines in 9.3 work together: signed in, expected tool list, no memory files, continue, fork, link, `.groundwork/` read without a prompt? What does a process cost in memory? | All, under 2 GB for three | Fresh sessions instead of forks. Copy instead of the link. |
| **S4** | Does Claude explore well with only our tools? Same questions as with its own. | Within 25% of the time, no worse in a blind comparison. 95% of anchors accepted in two tries. For 90% of cells that cite code, the code supports the claim, judged by hand. | Tune the tools. As a last resort use the built-in read tools, a weaker boundary that rules out sharing the app (section 12.3). |
| **S1** | Can AppKit scroll a 12 × 4 table with two web views in it, **and** can a daily VoiceOver user read, ask and pick in it unaided? | Both, within budget | Simplify cells. Any faster drawing method must keep the accessibility tree. |
| **S7** | Do hostile repos, old commits, issues and images fail? | No read outside the repos, no network request, no hidden text in a ticket. Run on a harness first, then on every app build and every Claude Code version. | Fix before using it on a real repo |
| **S9** | How much does Check miss? 10 branches with 40 planted departures and unplanned decisions. | Finds 80%, and under 20% of what it reports is false | Show it as a reading aid, without verdicts, and do not use it as a measure |
| **S5** | Do overlay prototypes help? 10 pairs. | 8 helped the choice | Drop step 4 |
| **S6** | Does grouping by job beat grouping by file? 5 engineers, 4 pairs. | 4 of 5 name the core difference faster | Order files by importance |
| **S8** | Can existing stories settle real design choices? 3 repos, with CDN fonts, mocked requests and 500 real names. Judged by a designer and a daily VoiceOver user. | 5 of 10 past decisions can be shown. Nudged values match the same change in code in 9 of 10. Nothing unintended is reached. | Sketches only, or drop step 5 |

**Lasting risks**

- **Claude Code changes under us.** The docs say `--bare`, which cannot use a subscription, will one day be the default for `-p`. We have no good fallback if sign-in stops working there.
- **Plan mode is good enough,** or Anthropic builds this. S2 compares them.
- **Confident and wrong.** Good presentation makes a wrong claim more persuasive.

---

## 14. How we will know it works

Counts stay in a local file.

| Question | Measure | Good | Bad sign |
| --- | --- | --- | --- |
| Do people return? | Tickets opened unprompted in week three | Most features | Few |
| Fewer surprises? | Review comments that reverse a decision. From step 3, **Made without you**, read with S9's miss rate. | Falls | Flat |
| Worth asking? | Share you made yourself, leaving out those that follow the repo | Over 60% | Under 40% |
| Is Claude honest? | Disputed cells, as a share of those challenged | Under 10% | Over 20% |

**First, one person uses the MVP for a month** on real tickets, alternating with plan mode. This needs no one's permission. **Then five engineers do**, from junior to principal, one of them a daily VoiceOver user, once Anthropic has confirmed. If it does not confirm, Groundwork stays a personal tool.

This is too small to prove an effect. It can answer three questions. Is it still opened in week three? Does a small bug cost over a minute extra, counting the wait? Can each person name a decision it saved? **If most cannot, we stop.**

---

## 15. Scope and build order

### 15.1 Where the MVP ends

| Step | You can now | Size |
| --- | --- | --- |
| 0. S2, then S3, S4, S1 and the S7 harness. Ask Anthropic. | Know whether to build it | M |
| 1. Compare | Ask "this pattern or that one?" and get the table with its starting rows, spread, shape, scenarios, Explain, Correct, Disprove, Activity and Copy | L |
| 2. Tickets | Panel, start from a session, ticket list, Ask someone, sources, Send, Export, first run | M |
| **The MVP ends here.** S7 on the real app, then a month of use. | | |
| 3. Check, after S9 | Compare built with decided | M |
| 4. Prototypes, after S5 and S6 | See where two ideas differ. Reuses change placing from step 3. | M |
| 5. Designs, after S8 | Choose sketches and Storybook designs in every state | M |

The MVP covers patterns and system design. Until step 5, UI options can be pasted in as pictures. Each later step must first pass its spike. If time runs short inside the MVP, sources and Export go first.

### 15.2 Later, if people keep using it

1. **Past decisions as evidence.** "You chose the outbox in March" as a row.
2. **Measured evidence.** Claude proposes one command, you approve it, and its output fills a cell.
3. **Chosen MCP servers while exploring.** This reopens the boundary in section 12.1.
4. **New stories written by Groundwork**, and Export as a web page.

### 15.3 Left out, and why

| Left out | Why |
| --- | --- |
| Patching your files to try an option in the running app | Other sessions share the checkout. The cost is real: you never see an option inside the whole app. |
| Code editor, debugger, terminal, finding callers and definitions | Your editor does these properly. `⌘O` goes there. |
| Running the build, PR review, CI, merging | Claude Desktop and your code host do this. |
| Chat | It would become the easy path. |
| Editable spec, splitting into tasks | A second source of truth would drift. |
| Freeform canvas and drawn diagrams | A tidy drawing looks truer than it is. Touches, Shape and scenarios carry the same facts and can be checked. |
| Issue tracker sync, live sharing | Pasting and Export need no accounts or network. |
| Other agents and platforms, plugins | Not needed to test the thesis |

---

## 16. Sources

Checked 2026-12-23. Other facts come from `CLAUDE-CODE-FACTS.md`, the CLI's own help (2.1.336) and `BRIEF.md`.

1. Augment, Intent vs Conductor: https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators
2. Claude Code deep links: https://code.claude.com/docs/en/deep-links.md
3. gpui-wry README: https://docs.rs/crate/gpui-wry/0.5.0/source/README.md
4. GPUI accessibility, documented in a fork: https://docs.rs/crate/rgpui/0.2.2/source/src/_accessibility.rs. Upstream behaviour is not verified.
5. GPUI's own repository: https://zed.dev/blog/gpui-own-repository
6. CodeEditSourceEditor README: https://github.com/CodeEditApp/CodeEditSourceEditor
7. CLI reference: https://code.claude.com/docs/en/cli-reference.md. Environment variables: https://code.claude.com/docs/en/env-vars.md
8. Hooks, including managed hooks: https://code.claude.com/docs/en/hooks.md
9. Showing one story by address: https://storybook.js.org/docs/sharing/embed. Addresses carry only simple values (https://storybook.js.org/docs/writing-stories/args), so the app sends properties as an `updateStoryArgs` event on the preview's channel. That, and adding styles from outside, are tested in S8 **[A]**.
10. Scroll events over a web view: https://developer.apple.com/forums/thread/120384
11. `rate_limit_event`: https://code.claude.com/docs/en/agent-sdk/typescript.md
