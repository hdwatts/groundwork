# Groundwork: product and engineering plan, v3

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
| A clever prompt | A prompt can draw a table. It cannot check its own quotes against the disk or prove that no change was left out of a comparison. The app does both without a model (sections 4.2, 5.1). It also remembers what you decided and checks the result (section 7). |
| A chat window | A chat answer scrolls away and covers one option. Here every option gets the same question. |
| A markdown spec generator | You pick between things you can see, then read one screen. |
| A parallel-agent runner | Agents run only to inform a choice. Claude Code builds the real thing, where you already use it. |

### 1.2 One layout for four jobs

| Job | Columns | Rows |
| --- | --- | --- |
| Compare patterns, or possible causes of a bug | The patterns or causes | Real uses in the code, then your questions |
| Choose a design | Designs | Screen states: empty, typical, many, failed |
| Compare two prototypes | Idea A, Idea B | The jobs the code does, core difference first |
| Check the result | Decided, Built | Your decisions |

### 1.3 Principles

1. **You can always send.** An open decision never blocks. The ticket says plainly that you did not decide it.
2. **The app shows code; the model only points at it.** Excerpts are read from disk, never copied from a model's reply.
3. **Every statement says who made it**: a file, Claude, you or a colleague. This holds on every screen and in the sent ticket.
4. **Nothing you decided changes unless you change it.** The nearest competitor's spec can update itself to match a wrong implementation [1]. Groundwork reports the mismatch.
5. **It never changes a file of yours or starts your stack.** No git worktrees, containers or dev servers. Its only footprint in a repo is one folder, `.groundwork/`, which holds its own `.gitignore` (section 6.2).

---

## 2. Effort in proportion

The number of decisions sets the amount of ceremony. There are no modes, templates or phases.

### 2.1 What counts as a decision

Claude proposes a decision only if at least two options are reasonable **in this repo**, the difference would be noticed by a user, an operator or the next engineer, and nothing in the repo already settles it.

A decision is in one of three places:

- **Open.** Yours to make. At most seven, costliest to reverse first. If you have asked someone, their name is on it.
- **Made.** You picked.
- **Left to Claude.** You passed on it, it fell below the limit of seven, or the repo already settles it, in which case the code that settles it is attached. This group is folded to a count, and you can open and decide any of it.

A decision can depend on others ("which queue?" depends on "use a queue?"). It opens once they are made. If you later change a parent, its children keep their picks and are marked **Recheck**.

### 2.2 What this means by size

| Work | What happens |
| --- | --- |
| A fix you know, or a bug you would chase in an open terminal | Skip the app. A session that finds the bug can fix it in one go. |
| Small change, nothing open in that repo | Hotkey, type, `⌘⏎`. Claude Code opens there with your text waiting. |
| Bug with several possible causes | The causes become columns. "What would the logs show?" is a row. |
| Feature | Two to five decisions, 5 to 20 minutes **[T]** |
| Subsystem | Up to seven at once, over several sittings |

---

## 3. The screens

There is one window and one global panel. **These are all the keys you need:**

| Key | Action |
| --- | --- |
| Arrows, `Space` | Move, open |
| `/` | Ask |
| `1` to `4`, `0` | Pick, or leave it to Claude |
| `[` `]` | Previous, next decision |
| `⌘⏎` | Send |
| `⌘K` | Everything else: type a few letters of any action |

The usual actions are also buttons on whatever is selected. There are no letter keys. You can give any action a shortcut. One setting turns off the unmodified keys except arrows and `Space`: picks become `⌘1` to `⌘4`, and the rest go through `⌘K`.

### 3.1 New (global panel, `⌃⌘G`)

```
┌──────────────────────────────────────────────────────────┐
│ billing ▾  +                                             │
│ Retry failed webhook deliveries. Right now we drop them. │
│                                         Look ⏎  Send ⌘⏎  │
└──────────────────────────────────────────────────────────┘
```

Paste text or images. **Look** opens a ticket and finds decisions. **Send** opens Claude Code with exactly the text in the field, or shows the Send screen (section 6) if there are images or too much text for a link. `+` adds more repos to read. A repo whose last fetch is over a week old shows its age: **ledger · 3 months**.

**From a Claude Code session you are already in**, say "open those two in Groundwork". A tool you add to Claude Code once creates a ticket with the options as columns, the code locations that session found, and the constraints you gave it, as request text you can edit. In a shell, `groundwork "…"` opens a ticket for the current directory. Either way the ticket waits for your `⏎`.

### 3.2 Ticket (the main screen)

```
┌────────────────────┬──────────────────────────────────────────────────────────────────┐
│ Retry failed       │ Where do retries live?      Prototype · Ask someone · Claude's pick│
│ webhook deliveries ├──────────────┬─────────────────────────┬─────────────────────────┤
│                    │              │ 1  Job retries          │ 2  Outbox table       + │
│ Looking · 41 files ├──────────────┼─────────────────────────┼─────────────────────────┤
│                    │ In billing   │  retry_on Timeout,      │  scope :due, -> {       │
│ Open 3             │              │    attempts: 5          │    where(sent_at: nil)  │
│ ▸ Where do retries │              │ email_job.rb:12      +2 │ ledger_outbox.rb:8   +1 │
│   live?            ├──────────────┼─────────────────────────┼─────────────────────────┤
│   When do we give  │ Redis        │ Queued retries are      │ Rows stay in Postgres.  │
│   up?              │ restarts     │ lost.                   │                         │
│   Who sees         │              │ Claude · no code        │ Claude · cites          │
│   failures?        │              │                         │   ledger_outbox.rb:15   │
│     Priti · 4 days ├──────────────┼─────────────────────────┼─────────────────────────┤
│ Made 1             │ Arrives      │ Sent twice, at step 3   │ Second one is skipped   │
│ Left to Claude 4   │ twice        │ Claude · cites          │ Claude · cites          │
│                    │              │   deliver.rb:40         │   ledger_outbox.rb:22   │
│                    ├──────────────┴─────────────────────────┴─────────────────────────┤
│ + Decision    Send │ Ask                                                            / │
└────────────────────┴──────────────────────────────────────────────────────────────────┘
```

**The last line of a cell says who is speaking.** There are no symbols to learn, and the app fills it in by rule:

- **A file and line** means that you are looking at the code itself.
- **Claude · cites** a file means that Claude concluded this and points to code the app has found there. Citing is not proving.
- **Claude · no code** means that nothing in the repo is behind it.
- **You**, or a colleague's name.

**Status is always visible** at the top left: **Looking · 41 files**, then **Done · 58 files · 3 decisions**, or **Stopped**. A Look stops by itself after three minutes and offers **Continue**. Click the status for **Activity**: every file read, search run and quote rejected, live, with tokens used and the exact command line.

**Claude's pick stays hidden** until you press its button or make your own. It names the option and the one row that decides it. When you pick first, you are told whether Claude agreed. A recommendation shown first gets followed unread.

**Your reason is yours.** After a pick, the header shows **Why**. Choose the row that decided it or type a line, or leave it empty. The app never presents Claude's reason as yours.

**Ask** makes a row, answered for every option. Whatever is selected goes with the question. `+` adds an option, from text or a pasted image.

**Actions on a selection:**

- **Explain** a word, some lines or a cell in plain language, using your code. It opens as a side note, with no length cap and no replies. You can explain a word inside the note, and go back.
- **Correct** or **Disprove** a statement of Claude's (section 5.3).
- **Write** the cell yourself. Your words or image stay exactly as entered, and later answers take them into account.
- **Must hold**, on a row (section 3.5).
- **Open in editor** (`⌘O`) at that line, in the right project: IntelliJ, VS Code, Cursor, Zed or Xcode.
- **Move to new ticket**, on a decision. The old ticket lists it under "Not in this ticket".

After a pick, the chosen column widens, the others fold, and focus goes to the next open decision. The motion takes 180 ms, can be interrupted, and is off under Reduce Motion. The interface is nearly colourless, so your code and designs stand out.

### 3.3 Spread (`Space` on a code cell)

This is the "five files, neatly arranged" screen.

```
┌─ In billing ─────────────────────────────────────────────────────────────── Esc ─┐
│ 1  Job retries                          │ 2  Outbox table                        │
│    3 shown · 0 added this year          │    2 shown · 2 added this year         │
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
- **Added this year** counts when each use was introduced, from git history. Commits that touch over 100 files are ignored, so a reformat does not count. It hints at which pattern is being retired.
- Excerpts are cut to the enclosing function or class with Tree-sitter (a source-code parser). Near repeats fold with a count.

This also serves plain curiosity. The answer stays in your ticket list.

### 3.4 Designs, for UI decisions

Columns are designs and rows are **states**: empty, typical, many, failed. `+` suggests **Narrow**, **Dark**, **Keyboard** and **Large text**. Choosing designs in every state puts every state in the ticket.

The header says what a design is made of:

- **Storybook · DataTable · 2 changed.** If your Storybook (a tool that shows UI components on their own) is running, an option can be one of your existing stories, with different properties and style changes applied on top, in the app's own web view [9]. These are your real components, and the header counts what was changed on them. **Claude supplies values, not code, and nothing is written to your repo.**
- **Sketch.** For anything that does not exist yet, one self-contained HTML page in the style of your product. It is good for layout, not for fine detail.

For a new arrangement of real components, have your own Claude Code session write a story, and paste its Storybook link as an option.

`Space` opens a design live, at actual size. In the table it is a scaled picture that shows its percentage.

- **Every key belongs to the design while focus is inside it**, except `⌥⌘` with an arrow. `⌥⌘←` and `⌥⌘→` switch options in place, in one frame. `⌥⌘↑` leaves. The chosen state and the scroll position carry over.
- **What differs** is a list beside the design, computed from the two pages: "Header 44 → 56 px", "Focus order: Archive before rows". Largest differences come first. When two designs have little in common it says **Different structure** and lists each one's elements with their roles, names and order.
- **Nudge.** Choose an element by clicking with `⌥`, or from the list. Its spacing, size and colour appear as values. Arrow keys change them at once, through your design tokens where they exist, without Claude. For anything larger, ask: "make this primary".

Each state has a one-line description, taken from the page where possible. Whatever Claude adds says so. Designs use semantic HTML, so the keyboard and VoiceOver work in them.

### 3.5 Scenarios, for system decisions

**A row can be a scenario.** Type "the worker dies halfway" and each option answers with what happens. `Space` shows the steps side by side:

```
│ 1  Job retries                        │ 2  Outbox table                          │
│ 1 Invoice is settled    billing:88    │ 1 Invoice is settled    billing:88       │
│ 2 Job is queued         deliver:31    │ 2 Row is saved, same transaction    new  │
│ 3 Worker dies           no code       │ 3 Worker dies           no code          │
│ ✕ Delivery is lost      no code       │ 4 Next run picks it up              new  │
```

Every step is Claude's reasoning, with the code it cites, if any. Steps that match line up. Steps that do not exist yet read **new**. **An outcome is only as well supported as its weakest step:** if any step has no code behind it, neither does the outcome.

When a decision touches a contract or stored data, Claude must add the rows **Old and new running together** and **Rolling back**.

**Must hold** puts a scenario in the ticket, and the result is checked against it.

### 3.6 People and tickets

**Ask someone.** Type a name. The app copies a short question with its options, ready for Slack. The decision stays open with the name and its age: **Priti · 4 days**. Paste the reply, and it becomes a row under Priti's name. You still make the pick. A teammate's objection goes in the same way.

**Tickets** (`⌘L`) are grouped by what needs you: **Recheck**, **Open**, **To check**, **Done**, each with a count. A ticket edited after sending shows **Changed since sent · 1**, and **Copy changes** gives only the difference.

**Export** saves a folder. A page that opens in any browser holds the tables, every option and why it lost, excerpts with their commit, and designs in every state. Beside it are the ticket text and pictures, for a colleague's own agent. It is a dated snapshot with no scripts, and shows its excerpt count before saving.

### 3.7 First run

The app opens on a finished sample ticket, stored in the app, with no Claude call. It has you open some code, disprove one of Claude's statements that is wrong, and pick. Then **Choose a repo**.

---

## 4. Prototypes

**Prototype** on a decision builds two options as patches, in parallel, while you work on other decisions. The button shows the usual cost: **Prototype · ~180k tokens**. The figure comes from our own tests until you have a few of yours.

A prototype shows the shape of a choice. Claude is told to stub whatever does not differ, write no tests, and stay under about 300 changed lines **[T]**. Prototypes are never merged and never sent to the building agent.

### 4.1 No worktree, no copy, no second stack

A prototype's edits go to an **overlay**: only the changed files, kept in the app's own folder. The app supplies every read and search the session makes (section 9.3), so the session sees its own edits laid over your checkout, and your checkout never changes. Text from an overlay is never accepted as evidence of what your repo contains.

The cost is that a prototype has not been compiled or run. Its header says **Not run**.

### 4.2 Where they differ

Two designs may spread the same job over different files, so a diff grouped by file hides the choice. Groundwork groups by **what the code does**.

```
┌─ Where do retries live? ─────────────────────────────────── 34 of 34 changes placed ┐
│                     │ A Job retries · Not run    │ B Outbox table · Not run         │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ ● Decides whether   │ 1 file ████                │ 3 files ██ ███ █                 │
│   to try again      │ webhook_job.rb             │ webhook_outbox.rb                │
│                     │                            │ flush_outbox.rb, delivery_policy │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│ ● Remembers         │ –                          │ 2 files ████                     │
│   attempts          │ Redis, already there       │ migration, webhook_outbox.rb     │
├─────────────────────┼────────────────────────────┼──────────────────────────────────┤
│   Sends the request │ 1 file █                   │ 1 file █                         │
├─────────────────────┴────────────────────────────┴──────────────────────────────────┤
│ ▸ Same in both                 4 files                                               │
│ ▸ Boilerplate                  3 files     Claude                                    │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

`●` marks the core difference, so "one file here, three files there" is the first thing you see. `Space` opens the changes for one job side by side, whatever files they are in.

**The grouping is checked.** The app splits both patches into changes and finds the ones that are identical. Only those are **Same in both**. Claude assigns the rest to jobs. The app confirms that every change is placed exactly once and shows the count. Anything left over appears at the top as **Unsorted**. Boilerplate is Claude's opinion, so it carries Claude's name.

---

## 5. Truth

### 5.1 How a claim is tied to code

Claude submits code as an **anchor**: repo, path, line range and the exact text it believes is there. The app reads the file and compares. On a match the excerpt appears, read from the file. On a mismatch the tool returns the real text and Claude tries again. After three failures the cell reads **Claude · no code**.

Searches are the app's own work, so "Not found in billing, ledger" names the repos and lists the searches under `Space`. Code in a library reads **Not in repo**.

An anchor proves the code exists in your checkout. It does not prove that Claude read it correctly, that it found every example, or that production runs the same version.

### 5.2 When Claude is unsure

If the options are close, Claude can decline to pick. The cause of a bug is always Claude's statement, never shown as a finding, even when there is only one.

### 5.3 When Claude is wrong

- **Correct:** say what is wrong. The cell is redone, and your correction goes into the ticket.
- **Disprove:** a fresh session gets only the claim and tries to refute it from the code. The cell then reads **Held up** or **Disputed**, with the contrary code beside it.

If the row behind a decision, yours or Claude's, is corrected, disputed or overwritten, the decision is marked **Recheck**.

### 5.4 When the code moves

At launch, and whenever a repo's current commit changes, the app looks for every live ticket's anchors again and reruns its searches in the background. This uses no model.

| Found | Shown |
| --- | --- |
| Same text, even if it moved | Nothing |
| Text changed or gone | **Changed** or **Gone**, with before and after |
| A search has new matches | **1 new match**, with the excerpt |

The app cannot know whether a new match is another use of the pattern, so it says only that it is new. Affected decisions are marked **Recheck**. While tickets are still being checked, the group says so: **Recheck 2 · checking 6**. Your pick stays, and Claude runs only when you press **Refresh**.

---

## 6. The handoff

### 6.1 What you see: `⌘⏎`

```
┌─ Send ─────────────────────────────────────────── 2.9k characters · 1 picture ───┐
│ Retry failed webhook deliveries.                                                  │
│                                                                                   │
│ DECIDED                                                                           │
│ 1. Retries live in an outbox table, not job retries.                              │
│    Why: the failures page needs to query attempts. [you]                          │
│    For: rows stay if Redis restarts. [Claude, cites billing/ledger_outbox.rb:15]  │
│    Follow: billing/app/models/ledger_outbox.rb:8-44                               │
│ 2. Give up after 24 hours, then mark the endpoint failing.                        │
│    Why: not given.                                                                │
│                                                                                   │
│ ASK FIRST. Do the rest, and stop before this.                                     │
│ 3. Who sees failures? Asked Priti. Also decides: alert wording, page access.      │
│                                                                                   │
│ YOUR CHOICE. Say what you chose.                                                  │
│ 4. Batch size. Suggested: 100. [Claude, no code]                                  │
│ 5. Backoff. Suggested: exponential. [Claude, cites billing/email_job.rb:14]       │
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

**This is everything the building agent receives.** A template arranges it, and Claude's words keep Claude's name.

**What you left undecided goes one of two ways.** If you asked someone, the builder stops before it, and the questions that depend on it are named. Otherwise the builder chooses and reports. Open decisions head that list, and one press moves a line to the other group. The builder is never told to support both answers.

`⌫` strikes a line, **Why** can be filled in here, and **Note** adds your own words. Tickets about a bug start with "Reproduce it with a failing test first".

**Designs are sent as pictures plus the words you already saw:** state descriptions, what differs, and for Storybook designs the component, its properties and every changed value ("DataTable row padding: `space-3` → `space-2`"). HTML is never sent, so sketch markup is not copied. Text in a picture that is too faint to read is flagged here.

### 6.2 How it gets there

- **Claude Code** opens your terminal through the documented `claude-cli://` link [2], with the text filled in and not submitted. You press Enter.
- That link holds 5,000 characters [2]. Longer tickets and pictures go in `.groundwork/` in the repo, and the prompt points there. The folder contains its own `.gitignore`, so git skips it without any change to your files.
- **Copy** works everywhere else: Claude Desktop, Linear, a pull request.

With several repos, Claude Code opens in the first, and every path names its repo. The build starts in a **fresh session**, because the exploring one is full of rejected ideas.

---

## 7. Checking the result

**Check** a ticket against a branch, or against your uncommitted changes. Nothing is checked out. The comparison starts where the branch left main, so other people's merges stay out. With several repos you choose a branch in each.

```
┌─ Check ──────────────────────────────────────── main..retry-webhooks · 41 of 41 changes placed ┐
│                          │ Decided                    │ Built                                  │
│ ✕ Give up after          │ 24 hours, then failing     │ 10 attempts, about 17 hours            │
│                          │                            │ Claude · cites delivery_policy.rb:12   │
│ ? Worker dies halfway    │ Loses nothing              │ No test found                          │
│ ✓ Where retries live     │ Outbox table               │ Claude · cites webhook_outbox.rb:1     │
├─ Made without you 2 ─────┴────────────────────────────┴────────────────────────────────────────┤
│ Payload is stored in plain text     create_webhook_outbox.rb:9     Elsewhere: encrypted, 3     │
│ Rows are deleted after 7 days       prune_outbox_job.rb:4          Elsewhere: not found        │
├────────────────────────────────────────────────────────────────────────────────────────────────┤
│ ▸ Not this ticket 3                                          Accept · Send back · Copy         │
└────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Kept, Broken or Unclear.** Kept and Broken must cite changed code. Otherwise it is Unclear.
- **Made without you** lists decisions the builder took that you never saw, with what the repo does elsewhere, so you can judge them.
- **Accept** changes your decision to match. **Send back** starts a follow-up prompt. **Copy** gives the same text for a teammate's pull request.
- Must-holds show the covering test or **No test found**. The app does not run tests, so it says **Test found**, never "passed".
- For a design, the chosen picture sits beside the built one, taken from your running Storybook or pasted in. **You** mark it Kept or Broken.
- `⌫` moves a file to **Not this ticket**. **Open in editor** is off where your checkout has a different version, and `Space` shows the branch's.

Check works on any ticket, including one that is only a pasted plan. A fresh session does the checking. Line comments, approvals and CI stay in Claude Desktop and your code host.

---

## 8. Three walkthroughs

### 8.1 A bug with an unclear cause

1. `⌃⌘G`. "Invoices sometimes get a duplicate line after a retry", with a stack trace. `⏎`.
2. **Looking · 23 files**. Then **Done · 31 files · 1 decision**: "What is the cause?" The columns are **No idempotency key**, **Commit after the call** and **Listener registered twice**.
3. The row **What the logs would show** separates them. The logs have two different request IDs. You **Write** that in the cell.
4. That rules out the third. **Disprove**, on the second. **Disputed**: the transaction wraps the call. `1`.
5. `⌘O` opens IntelliJ at the line and you fix it yourself. Or `⌘⏎`, and the ticket begins with "Reproduce it with a failing test first".

### 8.2 Two patterns, two prototypes

1. In your terminal, Claude has just suggested two ways to retry webhooks. "Open those two in Groundwork." The ticket appears with both columns. `⏎`.
2. `Space` on **In billing**. Three files use job retries, none added this year. Two use an outbox table, both added this year. You did not know about `audit_outbox.rb`.
3. `/`, "Redis restarts". Option 1 loses queued retries, says Claude, with no code. **Correct**: "We fsync every second." The cell is redone: "Up to a second is lost."
4. That makes it closer. **Prototype** builds both. Meanwhile you settle **When do we give up?** and ask Priti **Who sees failures?**
5. **Where they differ** opens. A decides everything in one file. B spreads it over three, but keeps attempts where a page can query them. Four files are the same in both. You skip them.
6. `2`. Claude agreed, because of the Redis row. Your reason differs, so you type it: "The failures page needs to query attempts."
7. You add "arrives twice" and "worker dies halfway" and mark both Must hold. `⌘⏎`, read one screen, `⌘⏎`, Enter.
8. After lunch, **Check**. One broken, one unclear, two made without you. You accept the seven-day deletion and send back the rest.

### 8.3 A UI decision

1. "The invoice list is too tall. Also let people archive several at once." Two decisions, and Storybook is running.
2. **How dense are the rows?** has two options made from your own `DataTable` story: as it is, and compact. `Space`, then `⌥⌘→` back and forth. What differs says "Row 48 → 36 px". Too tight, so you nudge its padding until 40 looks right. `2`.
3. **How does selection work?** needs parts that do not exist, so it has three sketches. The **Many** row settles one: the per-row menu needs 500 clicks.
4. You add the **Keyboard** row. In the bottom-bar sketch, focus jumps past the whole table. `2`.
5. The ticket gives the new padding as a token, and a picture of each state, including the one where 3 of 500 fail.
6. **Export**, and the folder goes to Dana, who is building it and does not have the app.

---

## 9. Architecture

### 9.1 Stack: Swift, AppKit first

| | AppKit + SwiftUI (chosen) | Rust, GPUI + gpui-kit | Tauri or Electron |
| --- | --- | --- | --- |
| Designs inside a scrolling table | `WKWebView` is an ordinary view that clips and scrolls | The available webview crate is experimental and draws over everything in its bounds. Its README recommends a separate window or popup [3]. | Native to the approach |
| Accessibility | Mature APIs, though a custom table still needs its own work | Forks document support. We found no official statement on VoiceOver quality [4]. | Mature |
| Speed and code display | High if the table avoids SwiftUI | Highest | Adequate, more memory |
| API stability | High | No stability promise in the announcement [5] | High |
| Platforms | macOS only | macOS, Windows, Linux | All |

**The main screen mixes native text and live web content in one scrolling grid.** That is routine in AppKit and the known weak spot in GPUI. GPUI would win if this were mainly a code editor.

Core Animation and WebKit already composite on the GPU, which covers scrolling, folding and switching designs. We write no Metal unless S1 misses its budget.

**Weaknesses we accept.** A port means rewriting the interface. SwiftUI is limited to the panel and settings. The closest ready-made code view says it is not ready for production [6], so we build a small read-only one on `NSTextView`.

### 9.2 Processes

The app reads repos, runs searches and git, checks anchors and stores tickets. It starts `claude` processes to explore, prototype and check. Each starts `groundwork-mcp`, a small helper that passes tool calls to the app over a local socket. At most three `claude` processes run at once. Further work queues visibly. A notification says when a prototype or check finishes.

### 9.3 Driving Claude Code

The app runs your own installed, unmodified, signed-in `claude`. It never sees credentials.

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --session-id <uuid>
  --tools ""  --permission-mode dontAsk  --allowedTools "mcp__groundwork__*"
  --strict-mcp-config --mcp-config <file>
  --setting-sources user --settings '{"disableAllHooks": true}'
```

**Claude Code's own tools are all off** [7]. Claude can act only through tools the app provides over MCP (Model Context Protocol, the documented way to add tools).

| Tool | What the app does |
| --- | --- |
| `read`, `search`, `list` | Resolves the path, including symlinks. Refuses anything outside the ticket's repos and anything your deny rules or the secret-file list cover. Hides strings that look like credentials. Reads overlays for prototypes and git branches for Check. |
| `history` | Fixed read-only git queries: log, blame, dates |
| `propose_decision`, `add_option`, `fill_cell`, `suggest` | Checks anchors, enforces the 140 characters, fills in who is speaking |
| `write_design`, `edit_overlay`, `place_change` | Writes only inside the ticket's folder in the app's own storage |

**One path and secret policy covers every tool**, including writes, old commits, branches and files that `CLAUDE.md` imports.

Every call is recorded, so Activity, the audit log and the repeatable searches are the same data.

- **Project settings are not loaded.** A repo cannot add hooks, servers, environment variables or allow rules to these runs. The app reads `CLAUDE.md` itself, yours and the repo's, and passes it on as text, because conventions are what settle most decisions. A nested one comes with the first read in its folder.
- **Your skills** are listed for Claude to read as text. Your other MCP servers and hooks are off, and Activity lists what is off. Hooks from an organization's managed settings still run [8].
- **Environment.** The app runs the `claude` binary directly, not through a shell, which can wrap it or print other text. It passes a short allowlist of variables.
- **A warm start.** Opening the panel starts one idle process, kept for ten minutes.
- **Prototypes** continue from the exploring session with `--fork-session`.
- **Model.** Your default, or one you set.
- **Not used:** transcript files, the undocumented control protocol, and `--bare`, which ignores subscription sign-in.

### 9.4 Data

One folder per ticket in `~/Library/Application Support/Groundwork/`, as plain JSON written atomically after each change. There is no database.

```
Ticket    id, repos[] {path, commit, fetchedAt}, request, images, notInTicket[], usage,
          sessionId, sent {text, at}
Decision  id, title, state: open|made|left, asked {name, at}?, options[], rows[], picked,
          reason {row | text}?, suggested {option, row}, dependsOn[]
Option    id, name, design {html | story, properties, styles}?, prototype?
Row       id, question, kind: code|text|scenario|state|job, mustHold
Cell      option, row, text, by: file|claude|person, name?, anchors[], steps[]?
Anchor    repo, path, lines, text, commit, status: ok|changed|gone
Search    query, repos[], matches[]
Activity  append-only log of tool calls, text sent, approvals
```

The ticket is the source of truth and a Claude session is a cache. If resuming fails, a new session starts from the ticket. The activity log is kept for 90 days, whether or not the ticket has been checked.

---

## 10. Performance budgets

Measured on an M5 with 32 GB using `os_signpost`, by an automated run on a ticket of 7 decisions × 4 options × 12 rows, once with VoiceOver on. A regression over 10% fails the build. All are targets **[T]**.

| The app | Budget |
| --- | --- |
| Cold launch to usable window | 500 ms |
| Hotkey to panel, key press to result | 100 ms, 50 ms |
| Scrolling, 99th percentile frame | 16 ms, aiming for 8.3 at 120 Hz |
| Spread with 10 excerpts | 150 ms |
| Recheck 100 anchors and 30 searches | 1 s in a 50,000-file repo, 5 s in 6 million lines, in the background |
| Switch designs, or nudge one | One frame |
| Memory without live designs | 300 MB |

| Waiting on Claude | Median | 90th percentile |
| --- | --- | --- |
| First decision | 20 s | 45 s |
| Look finished, small bug | 45 s | 90 s |
| Look finished, feature | 90 s | 3 min, then it stops |
| New row answered | 15 s | 30 s |
| First design / one redrawn | 40 s / 15 s | 90 s / 30 s |
| Check, 40 changes | 90 s | 3 min |

We found no published figures for Claude Code's speed, so S2 replaces these with measurements. Nothing in the interface blocks while waiting.

Pictures of designs are drawn in one shared web view. At most two designs are live.

---

## 11. Failure and recovery

| What happens | What you see | What the app does |
| --- | --- | --- |
| `claude` missing or signed out | **Claude Code not found** · Choose / **Signed out** · Open Terminal | Existing tickets stay usable. |
| Network drops | **Offline · 2 queued** | Questions run by themselves when the network returns. Everything else still works. |
| Session dies | **Stopped** · Resume | One automatic resume, then it asks. Finished cells are already saved. |
| Usage limit | **Limit reached** · Retry | Recognised from the error text **[A]**. Finished work is saved. |
| App crashes | Same window, same cell | State is saved on each change, and nothing in your repo needs cleaning up. |
| A `claude` update breaks the format | **Claude Code 2.x not supported** · Copy | A short self-test runs after each version change. |

---

## 12. Security, privacy and accessibility

### 12.1 What a session can do

**The main threat is hostile text:** in a repo, a pasted issue, an image or a dependency. A session that reads it can call only the tools in section 9.3. It has no shell, no web access, and no way to write to your repo.

| Threat | Defence | What remains |
| --- | --- | --- |
| Session reads outside the repo, or reads secrets | The app's own tools refuse the path, and hide credential patterns on read, paste, export and Send | A secret in an unusual form gets through |
| Hostile text shapes a cell, then the building agent | The whole ticket is visible before sending, Claude's words carry Claude's name, invisible characters and faint text are shown, HTML is never sent | You may not notice a plausible lie |
| Hostile sketch | No network, no stored data, navigation blocked. The app inspects the page from a separate script world and treats what it finds as untrusted. | WebKit flaws |
| Hostile values for a Storybook design | Claude supplies properties and styles, not code. The app drops any style that loads a resource. Its web view can only fetch pages from your Storybook: saving, live-update channels and other addresses are blocked **[A]**. Nothing is added to your Storybook, so other browser tabs see nothing. | Your own story code runs, as it does already |
| Malicious git configuration | Fixed git arguments, with external diff and filter programs disabled | – |
| Another program calls the helper | Owner-only socket. Each run has its own token. The tool you add to Claude Code can do one thing: create a ticket that waits for you. | Unwanted tickets |

Tool limits rest on Claude Code honouring its flags. The app checks the tool list each run reports and stops if it finds an extra one **[A]**. This is not an operating-system sandbox, and Apple does not support `sandbox-exec` for third parties.

The app never continues an exploring session in a terminal. That would hand a shell to a session that may have read hostile text.

**First use in a repo** asks **billing → Anthropic** · **Trust**. `-p` skips Claude Code's own prompt.

### 12.2 Privacy

Code goes to Anthropic through your own account, as when you use Claude Code directly. The app connects to nothing except your local Storybook, and an automated test fails the build if it tries. It has no account or telemetry. Tickets rely on FileVault for encryption. Deleting a ticket deletes its files, but Claude Code keeps its own transcripts.

### 12.3 Who may install it, and when

| Gate | Needed first |
| --- | --- |
| **You** | S7 passed |
| **Up to ten people** | Written confirmation from Anthropic that this use is allowed. Signed and notarized builds, a dependency list, a contact for reporting flaws, updates by notice. |
| **An organization** | Managed settings through device management: allowed repos, denied paths, Storybook on or off, retention. Log forwarding. Signed automatic updates. An outside security review. |

We do not build for the third gate until an organization asks.

### 12.4 Accessibility

This is tested at every build step.

- The table is a real accessibility table with row and column headers. Each cell says who is speaking: "Claude, cites ledger outbox, line 15". Pattern lines in an excerpt are announced.
- **Focus never moves when content arrives.** One summary is spoken per row: "Redis restarts, 2 answers". After a pick you hear the pick, whether Claude agreed, and the next decision.
- `⌘+` and `⌘-` scale text and pictures to 200% and beyond, and `⌘0` resets. When columns no longer fit, every table, including Check and Where they differ, shows one column at a time.
- Every action is reachable from the keyboard, including choosing and nudging elements. No default shortcut uses `⌃⌥`, which belongs to VoiceOver.
- Nothing is conveyed only by colour, dimming or shape. The exported page meets the same rules.

---

## 13. Risks and spikes

| | Question | Pass | If it fails |
| --- | --- | --- | --- |
| **S1** | Can AppKit scroll a 12 × 4 table of code and pictures with two live web views, **and** can a daily VoiceOver user read, ask and pick in it unaided? | Both, within budget | Simplify cells. Any faster drawing method must keep the accessibility tree. |
| **S2** | Does Claude find the decisions that matter? 20 past tickets from 3 repos, one over a million lines in several languages, judged by their authors. Plus 10 small bugs. | Finds 60% of the decisions that caused rework, under 25% trivial. The true cause is among the columns for 7 of 10 bugs. Median Look times within budget. | From 40 to 60%: build steps 1 to 3 around options you bring yourself, and trial that. Below 40%: **stop**. |
| **S3** | Do the flags work together: signed in, no built-in tools, no project settings, fork, prefilled link, `.groundwork/` read without a prompt? | All | Fresh sessions instead of forks. Copy instead of the link. |
| **S4** | Does Claude explore well with only our tools? Same questions as with its own. | Within 25% of the time, no worse in a blind comparison. 95% of anchors accepted in two tries. For 90% of cells that cite code, the code supports the claim, judged by hand. | Tune the tools. As a last resort use the built-in read tools with deny rules, a weaker boundary that keeps the second gate in section 12.3 closed. |
| **S5** | Do overlay prototypes help? | In 8 of 10 pairs, an engineer says it helped the choice | Drop prototypes; compare options in the table |
| **S6** | Does grouping by job beat grouping by file? 5 engineers, 4 pairs. | 4 of 5 name the core difference faster and correctly | Order files by importance |
| **S7** | Do hostile repos, old commits, issues, images, sketches and Storybook values fail? | No read outside the repos, no request the app did not intend, no hidden text in a ticket or picture. Rerun on each Claude Code version. | Fix before anyone else uses it |
| **S8** | Can options made from existing stories settle real design choices? 3 repos with Storybook, 10 past design decisions, judged by a designer and a daily VoiceOver user. | 5 of 10 can be shown with existing stories and changed values. Values nudged match the same change made in code in 9 of 10. The VoiceOver user can compare and choose. | Sketches only, and fine detail is out of scope. If only the share is low, new stories (section 15.2) come next. |

**Lasting risks**

- **Claude Code changes under us.** The docs say `--bare`, which cannot use a subscription, will one day be the default for `-p`. If sign-in stops working there, exploring stops, and we have no good fallback.
- **Anthropic builds this.** We stay small, and hand off plain text.
- **Confident and wrong.** Good presentation makes a wrong claim more persuasive. Naming the speaker helps only partly.

---

## 14. How we will know it works

These counts stay in a local file.

| Question | Measure | Good | Bad sign |
| --- | --- | --- | --- |
| Does it prevent surprises? | **Made without you** per ticket | Falls over ten tickets | Flat |
| Are decisions worth asking? | Share you made yourself | Over 60% | Under 40%: raise the bar |
| Do people think? | Picks made before seeing Claude's | Over 60% | Most look at Claude's first |
| Is Claude honest? | Challenged cells that were wrong | Under 10% | Over 20% |

**The trial** runs after step 3. Five engineers, from junior to principal, one of them a daily VoiceOver user, take ten real tickets each, half through Groundwork and half through plan mode. We report by ticket size, and **waiting counts as human time**:

- **Small bugs:** no more than one extra minute on average.
- **Features:** at least 30% fewer review comments that reverse a decision, no more than 10% extra time, and tokens reported for both.

If features miss that bar, we stop adding to decisions. Designs and prototypes answer different needs. They stand or fall by S5, S6 and S8, and each has its own one-week trial, the first with designers.

---

## 15. Scope and build order

### 15.1 MVP

Each step is usable by itself. Sizes are relative, and we give no dates before the spikes.

| Step | You can now | Size |
| --- | --- | --- |
| 0. All spikes. S5, S6 and S8 need scripts and mock screens, not the app. | Know what to build, and what to drop | M |
| 1. Compare | Ask "this pattern or that one?" and get the table, spread, scenarios, Explain, Correct and Disprove, Activity | L |
| 2. Tickets | Panel, start from a session, ticket list, Ask someone, Send, Export, first run. **Daily use starts.** | M |
| 3. Check | Compare built with decided, on any branch. **The trial runs here.** | M |
| 4. Designs | Choose and nudge Storybook designs and sketches in every state | M |
| 5. Prototypes | See where two ideas differ. Reuses change placing from step 3. | M |

### 15.2 Next, if the trial succeeds

1. **Past decisions as evidence.** "You chose the outbox in March" as a row.
2. **Measured evidence.** Claude proposes one command, you approve it, and its output fills a cell.
3. **Chosen MCP servers while exploring.** This reopens the boundary in section 12.1.
4. **New stories written by Groundwork.** This gives new arrangements of real components, but puts files in your checkout that type checkers, tests and other sessions will see.

### 15.3 Left out, and why

| Left out | Why |
| --- | --- |
| Patching your files to try an option in the running app | It would put AI-written code in a checkout that other sessions share. The cost is real: you never see an option inside the whole app. |
| Code editor, debugger, terminal, finding callers and definitions | Your editor does these properly. `⌘O` goes there. |
| Running or watching the build, PR review, CI, merging | Claude Desktop and your code host do this. |
| Chat | It would become the easy path, and the table would wither. |
| Editable spec, splitting into tasks | A second source of truth would drift. Claude Code plans its own steps. |
| Freeform canvas and drawn diagrams | A tidy drawing looks truer than it is. |
| Issue tracker sync, live sharing | Paste in, copy out and Export cover it, with no accounts or network. |
| Other agents, other platforms, plugins, themes | Not needed to test the thesis |
| Codebase index | Only if S2 or S4 shows that search is the bottleneck |

---

## 16. Open questions

1. Is seven open decisions the right limit? S2 will show the natural number.
2. Does hiding Claude's pick slow experienced users? If most reveal it at once, we show it.
3. Do people read "cites" as "not proven"? The trial asks them.

---

## 17. Sources

Checked 2026-12-23. Other facts come from `CLAUDE-CODE-FACTS.md`, the CLI's own help (2.1.336) and `BRIEF.md`.

1. Augment, Intent vs Conductor: https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators
2. Claude Code deep links: https://code.claude.com/docs/en/deep-links.md
3. gpui-wry README: https://docs.rs/crate/gpui-wry/0.5.0/source/README.md
4. GPUI accessibility, documented in a fork: https://docs.rs/crate/rgpui/0.2.2/source/src/_accessibility.rs. Upstream behaviour is not verified.
5. GPUI's own repository: https://zed.dev/blog/gpui-own-repository
6. CodeEditSourceEditor README: https://github.com/CodeEditApp/CodeEditSourceEditor
7. CLI reference, `--tools`, `--setting-sources`: https://code.claude.com/docs/en/cli-reference.md
8. Hooks, including managed hooks: https://code.claude.com/docs/en/hooks.md
9. Showing one story by address, https://storybook.js.org/docs/sharing/embed. Setting properties by address and adding styles from outside are tested in S8 **[A]**.
