# Groundwork: product and engineering plan, v1

*Groundwork is a working name. It avoids "Claude Code" as Anthropic's terms require. No trademark search has been done.*

Claims marked **[A]** are assumptions we have not verified. Numbers marked **[T]** are targets we chose, not measurements. Bracketed numbers refer to the sources in section 17. All code, file names and figures in the examples are invented.

---

## 1. The thesis

Every prompt leaves decisions unmade. The agent makes them for you, silently, and you find out in code review, when changing your mind is expensive.

**Groundwork finds those decisions before the build and puts each one in front of you as something you can look at and pick.** When you have picked, the ticket is finished, because the ticket is your request plus the decisions.

The object at the center is the **decision**. A decision is shown as a **table**:

- **Columns are options.** There are usually two or three. One can be "Today", meaning how the code works now.
- **Rows are questions.** "Where do we already do this?" "What happens if it arrives twice?" "What does it look like empty?"
- **Cells are evidence.** A cell holds real code from your repo, a clickable sketch, a flow, or a hunk from a prototype. A cell's text is capped at 140 characters.

There are two gestures. **Ask a question and you get a row**, answered for every option. **Pick a column and the decision is made.**

### 1.1 Why it is not one of the things that already exist

| It is not | Because |
| --- | --- |
| A chat window | A chat answer scrolls away and covers whichever option you happened to mention. Here every question is answered for all options, side by side, and stays where you put it. |
| A markdown spec generator | You never review a generated document. You pick between things you can see. Text for Claude Code is produced from your picks at the end, in one screen. |
| A parallel-agent runner | It runs agents only to inform a choice. Prototypes are thrown away. Claude Code builds the real thing, in your terminal or in Claude Desktop. |

### 1.2 One layout for four jobs

The same table does all of the app's work. This keeps the app small to build and quick to learn.

| Job | Columns | Rows |
| --- | --- | --- |
| Compare two patterns | The patterns | Real uses in this repo, then your questions |
| Choose a design | Sketches | Screen states: empty, one, many, error |
| Compare two prototypes | Idea A, Idea B | The jobs the code does, with the core difference first |
| Check the result | Decided, Built | Your decisions |

### 1.3 Principles

1. **You can always send.** An unanswered decision never blocks. Claude's pick stands in for it and is labelled as such.
2. **The app shows code; the model only points at it.** Every excerpt is read from disk by the app, never copied from a model's reply.
3. **A guess looks like a guess.**
4. **Nothing you decided changes unless you change it.** The nearest competitor's spec can update itself to match a wrong implementation, by its vendor's own account [1]. Groundwork reports the mismatch instead.
5. **It never starts your stack.** The app does not run dev servers, containers or tests, and does not create git worktrees.

---

## 2. Effort in proportion

The number of decisions sets the amount of ceremony. There are no modes, templates or phases.

### 2.1 What counts as a decision

Claude proposes a decision only if all three are true:

1. At least two options are reasonable **in this repo**.
2. The options lead to a difference that a user, an operator or the next engineer would notice.
3. Nothing in the repo settles it. If `CLAUDE.md` or a consistent convention does, it is not a question.

Choices that fail only the third test become **assumed** decisions: Claude's pick, plus the code that settles it. They sit folded in one line. You can open any of them and overrule it.

At most **seven** decisions are open at once, ordered by how costly each is to reverse. Anything beyond seven starts as assumed. A decision that depends on another ("which queue?" depends on "use a queue?") appears only once its parent is picked.

### 2.2 What this means by size

| Work | What happens | Your effort |
| --- | --- | --- |
| Typo, or a bug whose fix you know | Skip the app. If Claude Code is already open, type it there. | None |
| Small bug, no terminal open in that repo | Hotkey, type, `⌘⏎`. Claude Code opens in that repo with your text waiting. | One sentence, two keystrokes |
| Bug with unknown cause | Hotkey, type, `⏎`. Usually "0 decisions", with the relevant code found. Send. | Under a minute **[T]** |
| Feature | Two to five decisions, one or two with sketches or prototypes | 5 to 20 minutes **[T]** |
| Subsystem | Up to seven decisions, more as parents resolve | An hour or more, over several sittings |

We do not claim to beat a terminal that is already open and focused. For a small change, the app wins only by saving you from finding the window and the directory.

---

## 3. The screens

There is one window, one global panel and one small floating strip. Keys are active when no text field has focus. `?` shows them all.

### 3.1 New (global panel, `⌃⌥Space`, rebindable)

```
┌──────────────────────────────────────────────────────────┐
│ acme/billing ▾                                           │
│ Retry failed webhook deliveries. Right now we drop them. │
│                                              Look ⏎  Send ⌘⏎ │
└──────────────────────────────────────────────────────────┘
```

- The repo is the last one used. `⌘1` to `⌘9` switch repos.
- You can paste text (an issue, a stack trace) or images.
- **Send** skips everything and opens Claude Code with your text (section 6).
- **Look** opens a ticket and starts finding decisions.

Opening the panel also starts an idle `claude` process for that repo, so its startup time is hidden behind your typing (section 9.3).

### 3.2 Ticket (the main screen)

```
┌────────────────────┬────────────────────────────────────────────────────────────────┐
│ Retry failed       │ Where do retries live?                             Prototype P │
│ webhook deliveries ├──────────────┬────────────────────────┬────────────────────────┤
│                    │              │ 1  Job retries         │ 2  Outbox table      ◆ │
│ 3 open             ├──────────────┼────────────────────────┼────────────────────────┤
│ ▸ Where do retries │ In this repo │ email_job.rb:12–31     │ ledger_outbox.rb:8–44  │
│   live?            │   5 places   │ │retry_on Timeout,     │ │scope :due, -> {      │
│   When do we give  │              │ │  attempts: 5         │ │  where(sent_at: nil) │
│   up?              │              │ +2 more                │ +1 more                │
│   Who can see      ├──────────────┼────────────────────────┼────────────────────────┤
│   failures?        │ Redis        │ Queued retries are     │ Survives. Rows stay in │
│                    │ restarts     │ lost.                  │ Postgres.            ◆ │
│ 1 made             │              │ ░ guess                │ ▌ledger_outbox.rb:15   │
│   Signing          ├──────────────┼────────────────────────┼────────────────────────┤
│ 4 assumed          │ Arrives      │ ●─●─●─✕ sent twice     │ ●─●─●─● skipped, has   │
│                    │ twice        │ ▌deliver.rb:40         │ key  ▌ledger_outbox:22 │
│                    ├──────────────┴────────────────────────┴────────────────────────┤
│ Send ⌘⏎            │ [Row] Option  Decision │ Ask                                 / │
└────────────────────┴────────────────────────────────────────────────────────────────┘
```

**Left: the decisions.** Open ones first, then made, then assumed, each with a count. `J` and `K` move between them.

**Center: the table.** Arrow keys move between cells. Column headers and row labels stay in place as you scroll.

**The mark `◆`** is Claude's pick. A pick must name the row that decides it, and that row carries the mark too. You see "outbox, because of the Redis row", with no paragraph of reasoning.

**Cell footers** show what the claim rests on:

| Footer | Meaning |
| --- | --- |
| `▌path:line` solid bar | Rests on code. The app has confirmed that the code says this at this place. |
| `░ guess` hatched | Claude's reasoning, with no code behind it |
| `▪ yours` | You supplied it |

**Bottom: the ask field**, focused with `/`. `Tab` cycles what your text becomes, so there is no guessing about where it will land:

- **Row** (the default): a question, answered for every option.
- **Option**: another column. "What if we only retry from the dashboard?" All existing rows are answered for it.
- **Decision**: a decision Claude missed.

Whatever is selected goes along with the question: lines in an excerpt, an element in a sketch, or a whole cell.

**Keys on a table**

| Key | Action |
| --- | --- |
| `1` to `4` | Pick that option. Press again to unpick. |
| `D` | Leave it to Claude (becomes assumed) |
| `Space` | Open the cell large (section 3.3) |
| `B` (hold) | Blink: swap the neighbouring option into the same spot (section 3.4) |
| `X` | Challenge the cell (section 5.3) |
| `P` | Prototype the options (section 4) |
| `O` | Open the code in your editor at that line |
| `E` | Write the cell yourself: paste a number, log output or an image |
| `⌫` | Remove the row or option |
| `⌘Z` | Undo, for anything |
| `⌘.` | Stop what is running |

When you pick, the chosen column takes the width, the others fold to a thin edge, and the next open decision slides in. Clicking a folded edge brings it back. The motion takes 180 ms and is skipped when Reduce Motion is on.

### 3.3 Spread (`Space` on a code cell)

This is the "five files, neatly arranged" screen.

```
┌─ In this repo ─────────────────────────────────────────────────── 5 places · Esc ┐
│ 1  Job retries                          │ 2  Outbox table                        │
│ ┌ email_job.rb ──────────── 12–31 ┐     │ ┌ ledger_outbox.rb ───────── 8–44 ┐    │
│ │ class EmailJob                  │     │ │ class LedgerOutbox              │    │
│ │▌  retry_on Net::Timeout,        │     │ │▌  scope :due, -> {              │    │
│ │▌    wait: :exponential,         │     │ │▌    where(sent_at: nil)         │    │
│ │▌    attempts: 5                 │     │ │▌    .where("next_at < now()") } │    │
│ │   def perform(id)               │     │ │   def self.flush                │    │
│ └─────────────────────────────────┘     │ └─────────────────────────────────┘    │
│ ┌ sync_crm_job.rb ────────── 5–19 ┐     │ ┌ audit_outbox.rb ───────── 10–38 ┐    │
│ │▌  retry_on Crm::RateLimited,    │     │ │▌  scope :due, -> {              │    │
│ └─────────────────────────────────┘     │ └─────────────────────────────────┘    │
│ ┌ export_job.rb ──────────── 9–22 ┐     │                                        │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- Lines that make up the pattern have a bar and full contrast. The rest of the excerpt is dimmed.
- Excerpts are cut to the smallest enclosing function or class, found with Tree-sitter (a parser library for source code).
- Within a column, the clearest example comes first. Exact or near repeats fold under it with a count.
- `⌘`-click a name to open its definition as another card next to the current one. **[A]** The app looks for definitions with Tree-sitter and text search. If it finds several, it asks Claude which applies. It does not run language servers.
- `/` with lines selected asks about those lines. The answer becomes a row.

This screen also covers plain curiosity. "How do we handle retries?" is a question about the codebase with no ticket behind it. The patterns found become columns, and you can close it or carry on to a ticket.

### 3.4 Sketches, for UI decisions

When a decision is visual, columns are sketches and rows are **states**.

```
│          │ 1  Bar at the bottom   │ 2  Header turns into bar ◆ │ 3  Menu per row │
│ None     │ [picture]              │ [picture]                  │ [picture]       │
│ 3 picked │ [picture]              │ [picture]                  │ [picture]       │
│ 500      │ [picture]              │ [picture]                  │ [picture]       │
│ Failed   │ [picture]              │ [picture]                  │ [picture]       │
```

- A sketch is one self-contained HTML page per option. It takes a state name, so all rows come from the same page. Claude reads the repo's styles and components first so that it looks like your product.
- `Space` opens a sketch live and clickable. Holding `B` swaps the other option into exactly the same position. Differences jump out, the way astronomers once found moving objects by blinking two photographs.
- Click an element with `⌥` held, then type "tighter" or "make this the primary action". The change applies to that option in every state.
- Every live sketch carries the label **Sketch**. It is a drawing of the interface, not your running app.

States are the point. Agents tend to build the happy path. Choosing between designs in their empty, crowded and failed states means those states are in the ticket.

### 3.5 Flows, for system decisions

For architecture, a cell can be a **flow**: up to 12 ordered steps in lanes, such as App, Postgres, Worker, Customer.

- A step that exists today is solid and opens its code. A new step has a dashed outline. This shows how much of a design is already there.
- Steps shared by both options line up and dim, so what differs stands out.
- **A row can be a scenario.** Type "the worker dies halfway" and each option's flow is replayed under it, stopping at the step where it goes wrong.
- `M` marks a scenario **Must hold**. It goes into the ticket as a check, and the result is checked against it (section 7).

A scenario outcome is reasoning over code, not a simulation. Each step that rests on code links to it. The others are marked as guesses. A **proposed** cell, for a schema or an interface that does not exist yet, uses the same dashed outline.

---

## 4. Prototypes

Press `P` on a decision and Claude builds both options as patches, in parallel. You keep working on other decisions.

A prototype exists to show the shape of a choice. Claude is told to stub everything that does not differ, write no tests, and stay under about 300 changed lines **[T]**. Prototypes do not get merged.

### 4.1 No worktree, no second stack

A prototype session can read your checkout but cannot write to it. Its edits go through a tool that Groundwork provides, which stores only the changed files in the app's own folder. We call this an **overlay**. When the session reads a file it has already changed, it gets the changed version.

- There is no copy of your repo, no branch, no git worktree and no dev server.
- Your working files are not touched, so two prototypes can be built while you or another session keep working.
- The session has no shell. Nothing it writes runs.

The cost is honest and visible: a prototype has not been compiled or run, and its header says **Not run**.

### 4.2 Where they differ

A normal diff is grouped by file, which is the wrong grouping for a choice. Two designs may spread the same job over different files. Groundwork groups by **what the code does**.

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
│ ▸ Same in both                 4 files     checked                                   │
│ ▸ Boilerplate                  3 files     ░ guess                                   │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

- `●` marks the core difference. Core rows come first.
- `Space` on a cell opens its hunks (contiguous blocks of changed lines) beside the other option's hunks for the **same job**, whatever files they are in.
- "The core is one file here and three files there" is the first thing you see, drawn rather than written.

**How we keep the grouping honest.** The app, not Claude, splits both patches into hunks, and finds the ones that are identical in both. Only those are called **Same in both**. Claude assigns the rest to jobs. The app checks that each hunk is placed exactly once and shows the count. Anything unplaced appears in an **Unsorted** row at the top. "Boilerplate" is Claude's opinion, so it is marked as a guess and folded, never hidden.

Rows can be added here as anywhere: "How would we roll this back?"

### 4.3 Flip: try it in the app you already have running

`F` puts a prototype into your checkout, where your own dev server picks it up through its normal reload. A small floating strip stays above other windows:

```
┌────────────────────────────────────────┐
│ Yours    ▸ A    B             Put back │
└────────────────────────────────────────┘
```

`⌃⌥←` and `⌃⌥→` flip between yours, A and B while you look at the real app. One stack, one variant at a time.

This is the only feature that writes to your files, so its rules are strict:

1. It starts only if none of the files involved have uncommitted changes.
2. Before the first write, it saves the original bytes and a journal to disk.
3. **Put back** restores a file only if it still holds exactly what Groundwork wrote. If you or another tool edited it, the strip shows **1 edited** with **Keep** and **Restore**.
4. If the app crashes or quits, the next launch opens with **A is in your checkout** and **Put back**.
5. It refuses patches that touch migrations, dependency manifests, lockfiles, environment files, CI, `.git` or `.claude`. The button reads **Can't flip · migration**. Those prototypes can be compared, not run.
6. The first flip of each prototype shows the file list and asks for a click, because AI-written code is about to run in your stack.

Rule 5 means that the outbox option above cannot be flipped. That is a real limit for backend work. Flip mostly serves interface and logic changes.

---

## 5. Truth

### 5.1 How a claim is tied to code

Claude submits every code cell through a tool, as an **anchor**: a path, a line range, and the exact text it believes is there. Before accepting, the app reads the file and compares.

- **Match:** the cell appears. What you see comes from the file.
- **No match:** the tool returns an error with the actual text, and Claude has to correct itself. You never see the failed attempt.
- **Three failures:** the cell becomes a guess.

Counts and absences get the same treatment. "5 places" is the app's own count of accepted anchors. "Not found in this repo" is shown only with the searches behind it, which the app reruns itself. `Space` lists them.

**What this does not prove.** An anchor proves that the code exists and says what is shown. It does not prove that Claude read it correctly, or that it found every example. That is why the code is on screen beside the claim, and why challenging a cell takes one key.

### 5.2 When Claude is unsure

- Claims without an anchor are marked as guesses. The marking comes from the missing anchor, not from Claude's opinion of its own confidence.
- If the row that decides a pick is itself a guess, the mark is hollow, `◇` instead of `◆`.
- If the options are close, Claude can decline to pick. No mark is shown.

### 5.3 When Claude is wrong

`X` on a cell opens a one-line field.

- **Type what is wrong**, and the cell is redone with your correction. The correction travels with the ticket, so the building agent does not repeat the mistake.
- **Leave it empty and press `⏎`**, and a fresh session that has not seen the reasoning is given only the claim and asked to disprove it from the code. The cell then shows **Held up** or **Disputed**, with the contrary code beside it.

If a challenged cell was the deciding row for a pick, that decision moves to **Recheck**.

### 5.4 When the code moves

Each anchor stores a fingerprint of its text. When an anchored file changes, or you switch branch, the app looks for the text again.

| Found | Shown |
| --- | --- |
| Same text, same or different lines | Nothing. The line numbers update. |
| Text changed | `changed` on the cell. `Space` shows before and after. |
| Text or file gone | `gone` on the cell |

Decisions whose deciding row changed show **Recheck** with a count in the left column. Your pick stays. **Refresh** redoes only the affected cells. No model runs until you press it.

---

## 6. The handoff

### 6.1 What you see: `⌘⏎`

```
┌─ Send ───────────────────────────────────────────────────── 2.9k characters ┐
│ Retry failed webhook deliveries.                                             │
│                                                                              │
│ DECIDED                                                                      │
│ 1. Retries live in an outbox table, not job retries.                         │
│    Why: queued retries are lost when Redis restarts.                         │
│    Follow: app/models/ledger_outbox.rb:8-44                                  │
│ 2. Give up after 24 hours, then mark the endpoint failing.                   │
│ 3. Failures show on the endpoint page. Design: sketch-2.html                 │
│                                                                              │
│ ASSUMED. If you need to change one, say so.                                  │
│ 4. Exponential backoff with jitter, as in email_job.rb:14                    │
│ …                                                                            │
│                                                                              │
│ MUST HOLD                                                                    │
│ a. The same event arriving twice is delivered once.                          │
│ b. A worker dying halfway loses nothing.                                     │
│                                                                              │
│ NOT IN THIS TICKET                                                           │
│ Manual resend button.                                                        │
│                                                                              │
│ When you finish, list every decision you made that is not above.             │
├──────────────────────────────────────────────────────────────────────────────┤
│ + Note                                          Copy ⌘C      Claude Code ⌘⏎  │
└──────────────────────────────────────────────────────────────────────────────┘
```

This is the exact text that will be sent. It is built by a template from your picks, not written by a model, so it cannot say anything you did not see. Clicking a line returns to its decision. `⌫` strikes a line. **Note** adds your own words, unedited.

The ticket includes decided options with the one-line reason from the deciding row, rejected options by name, corrections you made, and chosen sketches. Prototype patches are left out by default, since they are stubs. A toggle includes them as reference.

Open decisions appear here as assumed, with Claude's pick. If Claude declined to pick, the line reads "Your choice. Tell me which."

### 6.2 How it gets there

- **Claude Code** opens your terminal through the documented `claude-cli://open?cwd=…&q=…` link [2]. The prompt is filled in and not submitted, so you still press Enter, and can switch to plan mode or add a thought first.
- That link holds at most 5,000 characters [2]. For longer tickets and sketches, the app writes a folder inside the repo's git directory (`.git/groundwork/`, located by asking git, since `.git` is not always a folder), and the prompt points to it. It is inside the project, so Claude Code should read it without asking, and it can never be committed. **[A]**, tested in S3.
- **Copy** works everywhere else: Claude Desktop, a running session, an issue tracker, a pull request. We found no documented way to open Claude Desktop with a prompt filled in, so we do not promise one.

The build starts in a **fresh session**. The exploring session is full of rejected ideas, and the ticket should be enough by itself. If it is not, that is a flaw in the ticket we want to see.

---

## 7. Checking the result

Groundwork notes the commit and any uncommitted changes when you send. Later, open the ticket and press `C`. The app takes the difference between then and now, or a branch you choose, and shows the table once more.

```
┌─ Check ──────────────────────────────────────── main..retry-webhooks · 41 of 41 changes placed ┐
│                          │ Decided                    │ Built                                  │
│ ✕ Give up after          │ 24 hours, then failing     │ 10 attempts, about 17 hours            │
│                          │                            │ ▌delivery_policy.rb:12                 │
│ ? Worker dies halfway    │ Loses nothing              │ No test found                          │
│ ✓ Where retries live     │ Outbox table               │ ▌webhook_outbox.rb:1–52                │
├─ 2 made without you ─────┴────────────────────────────┴────────────────────────────────────────┤
│ Payload is stored in plain text                         ▌create_webhook_outbox.rb:9           │
│ Rows are deleted after 7 days                           ▌prune_outbox_job.rb:4                │
├────────────────────────────────────────────────────────────────────────────────────────────────┤
│ ▸ Not this ticket   3 files                                                        Send back 2 │
└────────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Kept, Broken or Unclear.** Kept and Broken both need an anchor in the changed code. Without one, the answer is Unclear.
- **Made without you** lists decisions the builder took that you never saw. This is the most valuable list in the app. It shows what your ticket missed, and it is how we measure ourselves (section 14).
- For each row: **Accept** changes your decision to match, as an explicit act. **Send back** collects rows into a short follow-up prompt that opens the way the first one did.
- Must-hold checks link to the test that covers them, or say **No test found**. The app does not run tests, so it says **Test found**, never "passed".
- Work from other sessions in the same checkout lands in **Not this ticket**. You can drag files in or out.

A fresh session does the checking, so it is not defending its own earlier reasoning. There are no line comments, approvals, merging or CI here. Claude Desktop and your code host already do that well.

---

## 8. Three walkthroughs

### 8.1 A small bug (about 40 seconds [T])

1. `⌃⌥Space`. "CSV export drops the last row when a filter is on." `⏎`.
2. The ticket opens. The left column reads **0 open · 0 assumed**. The center shows one excerpt, `export_rows.ts:31–38`, with a bar on `slice(0, count - 1)`, and beside it the unfiltered path without the `- 1`.
3. `⌘⏎` shows a four-line ticket with that location. `⌘⏎` again opens Claude Code in the repo. Enter.

If you had already known the line, you would have used `⌘⏎` at step 1, or not opened the app at all.

### 8.2 Two patterns, two prototypes (the inspiring example)

1. "Retry failed webhook deliveries. Right now we drop them." `⏎`. The first decision appears while Claude is still reading: **Where do retries live?** Three more follow, along with four assumed.
2. `Space` on **In this repo**. Three files use job retries and two use an outbox table, arranged by pattern with the relevant lines marked. You did not know about `audit_outbox.rb`.
3. `/`, "Redis restarts", `⏎`. A row appears. Option 1 loses queued retries, marked as a guess. You know your Redis setup, so you press `E` and paste "AOF on, fsync every second". Claude redoes the cell: "Up to a second lost."
4. That makes it closer. `P` builds both, and you settle **Signing** and **When do we give up?** meanwhile.
5. **Where they differ** opens. A decides everything in one file. B spreads it over three, but only B keeps attempts where a page can query them, and the failures screen needs that. Four files are the same in both. You skip them.
6. `2` picks the outbox. **Who can see failures?** loses the option that relied on job logs.
7. You type two scenarios, "arrives twice" and "worker dies halfway", and mark both Must hold.
8. `⌘⏎`, read one screen, `⌘⏎`, Enter.
9. After lunch, `C`. One broken, one unclear, two made without you. You accept the seven-day deletion and send back the retry limit and the plain-text payload.

### 8.3 A UI decision

1. "Let people archive several invoices at once." One decision is visual, **How does selection work?**, with three sketches in four states.
2. The **500** row settles it. The per-row menu needs 500 clicks. `⌫` removes that option.
3. `Space`, then hold `B` to blink between the bottom bar and the header bar. The header version moves the table by 12 pixels when selection starts. You `⌥`-click the header and type "same height as the normal header". It redraws.
4. The header still feels right but you want to feel it on real data. `P`, then `F`. Your dev server reloads. `⌃⌥→` flips to the other version. You pick, then **Put back**.
5. The ticket carries the chosen sketch in all four states, including what happens when 3 of 500 fail, which nobody had asked about.

---

## 9. Architecture

### 9.1 Stack: Swift, AppKit first

| | AppKit + SwiftUI (chosen) | Rust, GPUI + gpui-kit | Tauri or Electron |
| --- | --- | --- | --- |
| Sketches inside a scrolling table | `WKWebView` is an ordinary view that clips, scrolls and sits under menus | The available webview crate is experimental and draws on top of everything in its bounds. Its README recommends a separate window or popup [3]. | Native to the approach |
| Code display | Good for excerpts. Needs work for huge files. | Excellent, with an editor component | Good |
| Accessibility | Mature, comes with standard controls | GPUI forks document AccessKit support and third parties describe it in gpui-kit. We found no official statement on VoiceOver quality [4]. | Mature |
| Speed | High if the table is AppKit, not SwiftUI | Highest | Adequate, heavier in memory |
| API stability | High | Now its own repository. The announcement promises no stability [5]. | High |
| Platforms | macOS only | macOS, Windows, Linux | All |

**The deciding point is that the main screen mixes native text and live web content in one scrolling grid.** AppKit does that with ordinary views. In GPUI it is the known weak spot. GPUI would win if the app were mainly a code editor, and it is not one. Large excerpts and whole-file editing go to your own editor through `O`.

**GPU rendering.** Core Animation and WebKit already composite on the GPU, which covers scrolling, folding, blinking and sketches. We write no Metal unless S1 misses its frame budget.

**Weaknesses we accept.** macOS only. A port would mean rewriting the interface. SwiftUI is unpredictable in large grids, so it is limited to the panel, settings and small static pieces. The table is a custom AppKit grid. The closest ready-made code view, CodeEditSourceEditor, says it is not ready for production [6]. We therefore build a small read-only excerpt view on `NSTextView` with Tree-sitter colouring, and do not build an editor.

### 9.2 Processes

```
 Groundwork.app ───────────── reads repo, stores tickets, checks anchors
   │ spawns                         ▲
   ├─ claude  (explore, one per active ticket) ──┐
   ├─ claude  (prototype A) ─────────────────────┤ each starts
   ├─ claude  (prototype B) ─────────────────────┤ groundwork-mcp
   │                                             ▼
   │                        groundwork-mcp ── Unix socket ──► app
   └─ WebContent processes (sketches, no network)
```

At most three `claude` processes run at once, and further work queues. `groundwork-mcp` is a small helper in the app bundle that speaks MCP (Model Context Protocol, Claude Code's documented way to add tools) and passes calls to the app.

### 9.3 Driving Claude Code

The app runs the user's own installed, unmodified, already signed-in `claude`. It never sees credentials.

```
claude -p --input-format stream-json --output-format stream-json --verbose
  --session-id <uuid>
  --tools Read,Grep,Glob
  --permission-mode dontAsk --allowedTools "mcp__groundwork__*"
  --strict-mcp-config --mcp-config <file>
  --settings '{"disableAllHooks": true, "permissions": {"deny": ["Read(.env*)", …]}}'
  --append-system-prompt <instructions>
```

- **Read-only by construction.** There is no shell, no edit tool and no web access. We do not rely on plan mode, which can run shell commands. In `dontAsk`, anything that would need approval is refused [7].
- **`CLAUDE.md` still loads**, because conventions are what settle most decisions. Hooks are off for these runs [8], so exploring triggers no notifications or scripts. Hooks from an organization's managed settings still run.
- **Results arrive as tool calls, not as text to parse.** The tools are `propose_decision`, `add_option`, `fill_cell`, `pick`, `write_sketch`, `read_file` and `edit_file` (prototypes only) and `place_change`. Each validates its input and can answer with an error. That is how bad anchors are corrected, how the 140-character cap is enforced, and why cells appear one at a time instead of after a long wait. Claude's plain text output is kept in a log and not shown.
- **A warm start.** A process launched with the panel waits idle for its first message. One is kept, for ten minutes.
- **Prototypes** resume the exploring session with `--fork-session`, so both start with the same understanding. The built-in `Read` would return the file on disk, not the overlay, so these runs get our own `read_file` in its place. `Grep` still searches the original files, a limit we accept for patches this small. A resumed session keeps its recorded system prompt, so prototype instructions go in the message.
- **`--bare` is not used.** It ignores subscription sign-in. The docs say it will become the default for `-p` one day, which would break us (section 13).
- **We never read transcript files**, and we do not use the undocumented control protocol. `SIGINT` stops a turn.
- **Finding `claude`.** A login shell can print other text or wrap the command in a function, as this machine's shell does. The app resolves the binary once, records the path, launches it directly with a captured environment, and skips any output line that is not valid JSON.

### 9.4 Data

One folder per ticket in `~/Library/Application Support/Groundwork/`. Plain JSON, written atomically after each change. There is no database: a heavy user makes hundreds of small tickets a year, and loading an index of those is trivial. We would move to SQLite if list loading passes 100 ms.

```
Ticket    id, repo, request, images, base {commit, dirty file copies}, sessionId, sentAt
Decision  id, title, state: open|made|assumed, options[], rows[], picked,
          suggested {option, decidingRow}, dependsOn {decision, option}
Option    id, name, sketch?, prototype?
Row       id, question, kind: code|text|state|scenario|job, mustHold
Cell      option, row, text (≤140), basis: code|guess|yours, anchors[], flow?, challenge?
Anchor    path, lines, text, textHash, symbol?, status: ok|changed|gone
Prototype baseHashes, files[], hunks[] {id, job, weight, sameInBoth}
Check     range, results[], madeWithoutYou[]
```

The ticket file is the source of truth. A Claude session is a cache. If `--resume` fails, a new session starts from the ticket.

---

## 10. Performance budgets

These are measured on the target Mac (M5, 32 GB) with `os_signpost`, in an automated run against a fixture repo of 50,000 files and a ticket of 7 decisions with 4 options and 12 rows each. A regression of more than 10% fails the build. All are targets **[T]**.

| What | Budget |
| --- | --- |
| Cold launch to usable window | 500 ms |
| Hotkey to panel accepting text | 100 ms |
| Key press to visible result (pick, move, fold) | 50 ms |
| Switch decision | 100 ms |
| Scrolling the table, 99th percentile frame | 16 ms, aiming for 8.3 on 120 Hz screens |
| Spread with 10 excerpts | 150 ms |
| Check one anchor | 5 ms |
| Flip, all files written | 200 ms |
| App memory, no live sketches | 300 MB |

For comparison, Bento reports a window in 0.39 s on an M5 Max.

**Sketch memory.** A live web view per cell would be ruinous. Each sketch is rendered in one shared off-screen view, one state at a time, and kept as a picture. At most two are live, which is what blinking needs.

**Waiting on Claude** is not in our control, and we have found no published startup figures. Targets for the first decision on screen are 20 s at the median and 45 s at the 90th percentile **[T]**, measured in S2. The interface does not block while waiting. Pending cells show a quiet pulse, and everything else stays usable, including Send.

---

## 11. Failure and recovery

| What happens | What you see | What the app does |
| --- | --- | --- |
| `claude` is missing or signed out | **Claude Code not found** · Choose / **Signed out** · Open Terminal | You sign in through Anthropic's own flow. Existing tickets stay readable. |
| Session dies midway | **Stopped** · Resume | Finished cells are already saved. Resumes, or starts fresh from the ticket. |
| Usage limit reached | **Limit reached** · Retry | Same. Recognised from the error text **[A]**, with a generic **Stopped** if not recognised. |
| No network | **Offline** · Retry | Reading, picking and copying the ticket all work. |
| Claude finds no decisions | **0 open** | Send is ready. You can add your own. |
| Too many or trivial decisions | `D` on each, or `⇧D` for all the rest | Counts toward our quality measure (section 14). |
| App crashes | Same window, same cell | State is saved on each change. A pending flip is offered for **Put back**. |
| `claude` update breaks the format | **Claude Code 2.x not supported** · Copy | A one-turn self-test runs after each version change. Tickets still copy as text. |
| Claude never calls the tools | **No answer** · Retry | One automatic retry, then stop. |

---

## 12. Security and privacy

**The main threat is hostile text in a repo**, such as a comment telling Claude to leak secrets. The defence is to give these sessions nothing to do harm with.

- **Exploring** can read files in the repo and call our tools. It has no shell, network or write access. Every path in a tool call is resolved, including symlinks, and refused outside the repo.
- **Sketches** are untrusted web pages. They load with no network: a content security policy, a WebKit rule list blocking all requests, and blocked navigation. They have no stored data and no bridge to the app.
- **Prototypes** are data until you flip one. Flip is the one place where generated code runs, hence its rules.
- **Tickets** go to an agent that can act. You see the exact text first. Invisible and bidirectional control characters are shown as visible marks. Nothing is submitted without your Enter.
- **Trust comes first.** `-p` skips Claude Code's trust prompt, so the app asks **Trust acme/billing?** before the first run in a repo.
- **Secrets.** The app denies reads of common secret files and keeps the user's own deny rules. A secret pasted in ordinary source can still be read, as in any Claude Code session.
- **The helper socket** is readable only by you, and each run has its own one-time token.

**Not a sandbox.** Read-only tools are enforced by Claude Code, not by the operating system. The app checks what the process reports at startup and stops if a tool we did not ask for is listed **[A]**. An operating-system sandbox around `claude` was considered. Apple does not support `sandbox-exec` for third parties, and it could interfere with sign-in.

**Privacy.** Code goes to Anthropic through your own Claude Code account, on the same terms as using it directly. The app itself makes no network connections. It has no account, telemetry or crash upload. Deleting a ticket deletes its folder and any copy under `.git/groundwork/`. The Claude Code sessions behind it are Claude Code's to keep or purge.

**Terms.** Before giving the app to anyone else, we get written confirmation from Anthropic that this use is allowed. Until then it is a personal tool.

**Accessibility.** The table is exposed to VoiceOver as a real table with row and column headers, and each cell reads its basis ("guess", "code, email_job line 12"). Every action has a key and a menu item. No meaning rests on colour alone, which is why marks differ in shape. Flows also read as ordered lists. Single-letter keys can be turned off.

---

## 13. Risks and spikes

Do the spikes first. Each has a pass bar and a fallback.

| | Question | Pass | If it fails |
| --- | --- | --- | --- |
| **S1** | Can AppKit scroll a 12-row, 4-column table mixing code and sketch pictures, with two live web views? | 99th percentile frame at or under 16 ms, under 300 MB without live views | Draw excerpts as cached layers. Then Metal text. Then reconsider GPUI with sketches in a separate window. |
| **S2** | Does Claude find the decisions that matter? 20 real past tickets from 3 repos, compared by their authors with what came up in review. | It finds 60% of the decisions that caused rework. Under 25% of proposals are judged trivial. First decision within 20 s at the median. | Tune for a week. If still under 40%, **stop and rethink**: the thesis rests on this. The pattern and prototype tables would still stand as a smaller tool. |
| **S3** | Do the launch flags work together: signed in by subscription, `CLAUDE.md` loaded, hooks off, only our tools, fork with different tools, ticket read from `.git/groundwork/` without a prompt? | All, on the current version | Ticket in a git-ignored folder. Fresh sessions instead of forks. Final JSON output instead of tools. |
| **S4** | Are anchors accurate? | 95% accepted within two tries. In a hand check of 100 cells, 90% of accepted anchors support their claim. | Let the app offer candidate excerpts by ID and have Claude choose. |
| **S5** | Can Claude write a useful prototype with our edit tool and no shell? | In 8 of 10 pairs, an engineer says the comparison helped the choice | A copy of tracked files in the app's cache, still with no shell and no stack. This is a second copy of the repo, so it would ask first. |
| **S6** | Is grouping by job better than by file? 5 engineers, 4 pairs each. | At least 4 of 5 name the core difference faster and correctly | Order files by importance and drop job rows |

**Lasting risks**

- **Claude Code changes under us.** `--bare` may become the default for `-p`, or the stream format may shift. All of this sits in one small module, with a self-test per version. If subscription sign-in stops working with `-p`, exploring stops working, and we have no good fallback.
- **Anthropic builds this.** Claude Desktop already has plan mode and visual diffs. We stay small, and the handoff is plain text that works with whatever they ship.
- **Confident and wrong.** Good presentation makes a wrong claim more persuasive. Guess marks, challenges and code beside every claim help, but do not remove this risk.
- **Rubber-stamping.** If people always accept Claude's pick, the app is ceremony. Section 14 measures it.

---

## 14. How we will know it works

The app keeps counts in a local file that you can open and delete. Nothing is sent.

| Question | Measure | Good | Bad sign |
| --- | --- | --- | --- |
| Does it prevent surprises? | **Made without you** per ticket, at Check | Falls over the first ten tickets | Flat |
| Are the decisions worth asking? | Share made by you, not left with `D` | Over 60% | Under 40%: raise the bar for asking |
| Do people look? | Picks differing from Claude's, or made after opening a cell or adding a row | Over 40% | Over 90% take Claude's pick within 5 seconds |
| Is Claude honest? | Challenged cells that turn out wrong | Under 10% | Over 20% |
| Is it quick for small work? | Time from hotkey to Send with 0 open | Under 60 s | People stop using it for small tickets |

**The trial before calling the MVP done.** Four engineers, from junior to principal, do ten real tickets each. Half go through Groundwork and half through Claude Code's plan mode, alternating. We compare total human minutes from idea to merged, and the number of review comments that reverse a decision. If Groundwork does not win on the second without losing badly on the first, we do not expand it.

---

## 15. Scope and build order

### 15.1 MVP, each step usable by itself

Sizes are relative. We will not give dates before the spikes are done.

| Step | You can now | Size |
| --- | --- | --- |
| 0. Spikes S1 to S4 | Know whether to continue | M |
| 1. Ask and compare | Ask "this pattern or that one?" and get the table, the spread, checked anchors, rows, challenges | L |
| 2. Tickets | Global panel, decisions, picks, assumed, Send. **Daily use starts here.** | M |
| 3. Check | Compare what was built with what was decided | M |
| 4. Prototypes (S5, S6) | Build two and see where they differ. Reuses hunk placing from step 3. | M |
| 5. Sketches and flows | Decide UI and system questions by looking | M |
| 6. Flip | Try a prototype in your running app | S, but careful |

If time runs short, step 6 goes first. It carries the most risk to your files and helps the fewest tickets.

### 15.2 Next, in this order, if the trial succeeds

1. **Start from a Claude Code session.** "Put those two suggestions in Groundwork" opens a table from a conversation you are already having. It is one more tool on the existing helper.
2. **Past decisions as evidence.** "You chose the outbox in March" as a row, found among your own tickets.
3. **Share a table** as a single read-only file, for a teammate to look over.
4. **Measured evidence.** Claude proposes one command, you see and approve it, and its output fills the cell with a `ran` mark.

### 15.3 Left out, and why

| Left out | Why |
| --- | --- |
| Code editor, debugger, terminal, language servers | You have these. `O` opens your editor. |
| Running or watching the build, PR review, CI, merging | Claude Desktop and your code host do this. |
| Git worktrees, containers, dev servers | One stack fits in memory, and it is yours. |
| Chat | It would become the easy path, and the table would wither. |
| Editable spec document | Two sources of truth would drift. **Note** covers free text. |
| Splitting a ticket into tasks | Claude Code plans its own steps well. Decisions are what it lacks. |
| Freeform canvas | Arranging boxes is work. The table arranges itself. |
| Issue tracker sync | Paste in and copy out cover it. Sync brings accounts, tokens and network access. |
| Other agents, Windows, Linux, teams, accounts, plugins, themes | Not needed to test the thesis. Light and dark follow the system. |
| Codebase index or embeddings | Search tools plus checked anchors come first. We add an index only if S2 or S4 shows that search is the bottleneck. |

---

## 16. Open questions

1. Is seven open decisions the right limit? S2 will show the natural number.
2. Does showing Claude's pick up front bias people too much? The alternative is to show it after you open a cell. We start with it visible because juniors gain from it, and the trial will tell.
3. Do seniors want the assumed list expanded? It holds the choices they are most likely to disagree with.
4. Can the self-contained HTML sketch look enough like a product with a complex design system? If not, Flip matters more than its place in the build order suggests.

---

## 17. Sources

Checked 2026-12-23. Facts about Claude Code not cited here come from `CLAUDE-CODE-FACTS.md`, and facts about other products from `BRIEF.md`.

1. Augment, Intent vs Conductor: https://www.augmentcode.com/tools/intent-vs-conductor-macos-agent-orchestrators
2. Claude Code deep links, including the 5,000-character limit and prefilled, unsent prompts: https://code.claude.com/docs/en/deep-links.md
3. gpui-wry README, "experimental", drawing over GPUI content: https://docs.rs/crate/gpui-wry/0.5.0/source/README.md
4. GPUI accessibility: documented in a fork, https://docs.rs/crate/rgpui/0.2.2/source/src/_accessibility.rs. For gpui-kit we have only third-party descriptions, such as https://alternativeto.net/software/gpui-kit/about/. Upstream behaviour is not verified.
5. GPUI's move to its own repository: https://zed.dev/blog/gpui-own-repository
6. CodeEditSourceEditor README: https://github.com/CodeEditApp/CodeEditSourceEditor
7. Permission modes, `dontAsk`: https://code.claude.com/docs/en/permission-modes.md
8. Turning hooks off for one run: https://code.claude.com/docs/en/hooks.md
