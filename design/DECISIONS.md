# Decisions on reviewer feedback

## Round 1 (v1 → v2)

**Calls:** *MVP* = in the plan now. *Later* = named in section 15.2 or behind a gate in 12.3. *Solved another way* = the need is met by a different mechanism. *Declined* = not planned. Section numbers refer to v2.

### The six changes that answer most of the feedback

1. **All of Claude Code's own tools are off. Every read, search and git query goes through the app's tools** (9.3). This one mechanism provides the enforced read boundary, secret filtering, the audit log, the live Activity view, git history, several repos per ticket, checking a branch without checking it out, prototypes that see their own edits, and counts that can be rerun.
2. **Marks are assigned by rule, and any sentence Claude wrote is at best "inferred"** (3.2). The marks carry through to the sent ticket.
3. **Flip is gone. Previews replace it** (3.4): variants built from your real components, in the Storybook you already have running, as new files only.
4. **One page inspector for designs** (3.4) gives the What differs list, state descriptions, keyboard selection of elements, exact numbers, and component names for the ticket.
5. **"Assumed" is gone** (2.1). It hid four situations: settled by the repo, left to Claude, waiting for a person, and simply unanswered.
6. **One exported record** (3.6) serves teammates without the app, committed decision history and a senior's review before sending.

### Contradictions and overstated claims

| # | Finding | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| C1 | "Refused outside the repo" is true only of our tools, not of built-in Read, Grep and Glob | Elena | MVP, fixed at the root | Built-in tools are off, so there is no second path. The remaining dependence on Claude Code honouring its flags is stated in 12.1 and tested in S7. |
| C2 | Our `read_file` was never said to follow the deny rules | Priya | MVP | There is now one read tool with one set of rules. |
| C3 | A guess loses its mark in the sent ticket | Priya, Elena | MVP | Marks are part of the text the builder receives, and Claude's words are tinted on screen. |
| C4 | A solid bar on a conclusion overclaims; the legend says "the code says this" | Priya, Marcus | MVP | Quoted now means only what the app read or counted. Scenario outcomes, step order and bug causes can never be quoted. |
| C5 | `E` means two different things in 3.2 and 8.2 | Maya | MVP | `E` stores your words exactly and nobody rewrites them. Having Claude redo a cell is `X`, Correct. Both trigger Recheck if the deciding row changed. |
| C6 | "0 open" looks the same while searching and when finished | Marcus, Theo | MVP | A permanent status line reads Looking, Done or Stopped, with counts. |
| C7 | Sketches are "[picture]" to a screen reader | Aiko | MVP | Semantic HTML, a description per state, the Elements list and the What differs list. |
| C8 | "Every action has a key", but selecting elements, definitions and dragging do not | Aiko, Maya | MVP | Elements can be chosen from a list, `⌫` replaces dragging, and arrows unfold columns. |
| C9 | "You see the exact text first" is false for sketch HTML and attached files | Elena | MVP | The HTML is never sent. Pictures and words that are already on screen go instead. The panel's Send carries only what is visible in the field, with invisible characters shown. A second screen there would only repeat your own words. |
| C10 | Sketches have "no bridge", yet `⌥`-click needs a channel | Elena | MVP | Stated plainly: the app inspects the page from a separate script world and treats results as untrusted. |
| C11 | Accessibility is credited to "standard controls", but the table is custom, and S1's fallbacks could remove it | Aiko | MVP | S1 now requires a daily VoiceOver user to succeed. A fallback that loses the accessibility tree is not allowed. |
| C12 | Changing a parent decision is undefined; only one parent is allowed | Priya | MVP | Children keep their picks and are marked Recheck. Several parents are allowed. |
| C13 | S2 is undefined between 40% and 60% | Marcus | MVP | In that range we build around options people bring themselves, and the trial decides. |
| C14 | Copy may or may not record the starting point for Check | Sam | MVP | It does, as Send does. |
| C15 | "Not in this ticket" has no way to be filled | Sam | MVP | Moving a decision to a new ticket fills it. You can also add a note. |
| C16 | "List loading" is mentioned but there is no list | Sam | MVP | Added as Tickets, 3.6. |
| C17 | The small-bug example is too easy, and searching twice is slower than an open terminal | Marcus, Maya | MVP | The walkthrough is now a bug with three plausible causes. 2.2 says to stay in an open session for chasable bugs. |

### Requests

| # | Request | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| R1 | Show the agent's work live, with rejected quotes and the command line | Maya, Theo | MVP | A by-product of C1. It also makes the wait useful for learning. |
| R2 | Resume the session in a terminal | Maya | MVP | Copies one command. |
| R3 | Start from an existing Claude Code session, and from the shell | Maya | MVP | The inspiring comment begins this way, and the helper already exists. The ticket waits for `⏎`, so a hostile session cannot start work. |
| R4 | Own skills while exploring | Maya | MVP, as text | Skills are mostly instructions. Including them as text adds no new powers. |
| R5 | Own MCP servers while exploring | Maya | Later | It would reopen the one boundary that Elena, Priya and Sam rely on. It needs its own design. |
| R6 | Own hooks while exploring | Maya | Declined | Her guard hook protects sensitive reads. With no built-in tools running, there is nothing for it to intercept, and the read tool honours her deny rules. Activity shows which hooks are off. |
| R7 | Git history as evidence; show which pattern is current | Maya, Theo | MVP | "Newest use" on each pattern prevents copying a retired one, for very little cost. |
| R8 | A key for every mouse gesture; all keys rebindable; no `⌃⌥` | Aiko, Maya, Jonas | MVP | Removing Flip also removed two of the three global shortcuts. |
| R9 | Check without a prior ticket, on any branch, without checking it out | Maya, Marcus, Sam | MVP | A pasted plan is a ticket with no decisions, so no new mode is needed. |
| R10 | Usage per ticket, and cost shown before Prototype | Sam, Maya | MVP | Uses reported tokens and your own history. We show no money, because the figure is only an estimate. |
| R11 | Model choice | Maya | MVP | One setting. |
| R12 | Time targets for a finished Look, Check and first design | Marcus, Maya, Jonas | MVP | Targets in section 10, measured in S2. Look has a hard stop. |
| R13 | Explain this, for words and code | Theo | MVP | One note, no replies, not in the ticket. It gives a junior what they would leave the app for without starting a chat. |
| R14 | "Ask someone" as a decision state | Theo, Sam | MVP | Without it, an unanswered product question looked like a default. The builder is told not to choose. |
| R15 | Add a teammate's objection under their name | Sam | MVP | Same mechanism as R14. |
| R16 | First run with a sample ticket | Theo | MVP | Three actions, stored in the app, no Claude call. |
| R17 | Hide Claude's pick, as a setting | Theo; Jonas for visual decisions | Solved another way | Hidden by default for everyone, with one key to show it. A setting would leave the bias in place for the people who most need it gone. Reversible, see section 16. |
| R18 | Visible buttons, fewer things to remember | Theo, Elena | MVP | Buttons on the selected cell, six keys to learn, and no Row/Option/Decision cycling. |
| R19 | Several repos in one ticket | Priya | MVP | Cheap once the app owns reading and searching. Every count and "not found" names its repos. |
| R20 | A decision record that can be committed | Priya | MVP | See R21. |
| R21 | A shareable read-only file | Sam, Theo | MVP | One generator, HTML or Markdown, with reasons for rejected options. It is a dated snapshot, so it does not become a second source of truth. |
| R22 | Rerun counts and absences later | Priya | MVP | Runs without a model on reopening. This catches the new sixth writer. |
| R23 | A rollout flow for old and new versions | Priya | MVP | Two required scenario rows for contract or data changes. No new feature. |
| R24 | Test on millions of lines and several languages | Priya, Maya | MVP | In S2 and in the reopen budget. |
| R25 | Variants from real components in a running Storybook or dev server | Jonas | MVP for Storybook; dev server later | See "The Flip question" below. |
| R26 | Refine a variant after seeing it for real | Jonas | MVP | Previews are redrawn by asking, in place, and the change stays in the option. |
| R27 | A fidelity test with a bar | Jonas | MVP | S8. |
| R28 | Swap keeps scroll, state and focus; choose the pair; toggle as well as hold | Jonas, Aiko | MVP | Arrows choose, `B` swaps with the last seen, tap or hold. |
| R29 | Actual-size pictures; width, dark, keyboard and large-text states | Jonas, Aiko | MVP | Suggested rows, not forced ones, to keep the default table small. |
| R30 | An image or Figma frame as an option | Jonas | MVP | Paste an image. No Figma connection. |
| R31 | Component names and tokens in the ticket | Jonas | MVP | Comes from the inspector. |
| R32 | Put built beside chosen, for looks | Jonas | MVP, partly | Check shows the chosen picture and you judge. Claiming that Claude can judge looks would be dishonest. |
| R33 | Slow replay of transitions | Jonas | Later | Useful for few decisions. Previews already animate live. |
| R34 | Describe the app's own craft | Jonas | MVP | A few sentences in 3.2. |
| R35 | Text to 200%, one option at a time when narrow, Increase Contrast | Aiko | MVP | The single-option layout is also her linear view. |
| R36 | Defined focus and spoken summaries | Aiko | MVP | 12.4. Nothing arriving moves focus, for anyone. |
| R37 | VoiceOver in spikes, budgets and the trial | Aiko | MVP | S1, section 10 and section 14. |
| R38 | Automatic resume and queued questions | Aiko | MVP | Questions are saved anyway. |
| R39 | Bug causes as options, never shown as fact | Marcus | MVP | The table already fits. |
| R40 | Named editors, right project, right line | Marcus | MVP | IntelliJ is first in the list. |
| R41 | "Used by" | Marcus | MVP, as Matches | Text matches, labelled as such. No model involved. |
| R42 | Say when code is in a library | Marcus | MVP | Not in repo. Reading library sources is out: the editor does it properly. |
| R43 | Trial reported by ticket size, with real numbers and tokens | Marcus, Sam | MVP | Section 14. |
| R44 | "Failing test first" for bugs | Marcus | MVP | A default line you can strike. |
| R45 | Ticket list; new ticket from a decision; notification when done; "what does the repo do elsewhere" at Check | Sam, Theo | MVP | Each is small and serves daily resuming or judging. |
| R46 | Keep the pasted issue link | Sam | MVP | The request text is kept as you typed it. |
| R47 | Local audit log | Elena | MVP | A by-product of C1. |
| R48 | Secret scan on paste, storage and Send | Elena | MVP | One filter, applied wherever text enters or leaves. |
| R49 | Adversarial test per `claude` version | Elena | MVP | S7, before anyone else uses the app. |
| R50 | Trust prompt that lists repo settings and asks again on change | Elena | Solved another way | Project settings are no longer loaded, so there is nothing to list or to change. The prompt now says where code goes. |
| R51 | Minimal environment, retention limit | Elena, Priya | MVP | Allowlist; changed-file copies and logs expire after 30 days. |
| R52 | Signed builds, dependency list, update route, disclosure contact | Elena | Second gate, 12.3 | Needed before other people install it, not before one person runs their own build. |
| R53 | Managed policy, log forwarding | Elena | Third gate, 12.3 | Needed for 300 people. Building it now would slow the product for everyone, with no one yet to use it. The log and settings formats are ready for it. |
| R54 | Send into an existing tmux pane | Maya | Declined | Copy does it. Typing into other people's terminals is fragile. |

### Proposed cuts

| # | Cut | Proposed by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| K1 | Flip | Aiko, Marcus, Maya, Priya, Sam, Theo; Elena unless rebuilt | **Cut** | See below. |
| K2 | Prototype patches in the ticket | Elena | Cut | They are stubs. Sending them invites copying. |
| K3 | `.git/groundwork/` | Elena | Cut | Replaced by a visible, git-ignored folder. |
| K4 | `⌘`-click definitions, and Claude choosing one | Jonas, Priya, Sam, Marcus | Cut | Matches lists places without a model, and `O` opens the real tool. |
| K5 | Drawn flow lanes, animated replay | Maya, Marcus, Theo, Aiko, Jonas | Cut | Step lists side by side keep the part Priya valued most: seeing where each design fails. A drawing made the reasoning look truer than it was. |
| K6 | Cycling Row, Option, Decision | Theo | Cut | Ask always makes a row. `+` adds the others. |
| K7 | An empty `X` that means "disprove" | Theo | Cut | Two labelled actions. |
| K8 | Dragging files in Check | Sam, Maya, Aiko | Cut | `⌫`. |
| K9 | The Boilerplate row | Maya | Kept | The inspiring comment asks for exactly this. It is folded, marked as inferred and never hides anything. |
| K10 | `⌥`-click to change a design | Priya | Kept | It is the main way Jonas works, it has a keyboard path, and it costs a backend engineer nothing. |

### The Flip question

Most reviewers would cut Flip because it wrote AI code into a checkout that other sessions share, needed six rules and a recovery journal, and refused migrations. Jonas would keep it because sketches were lookalikes and it was the only way to see real components. **They were objecting to the mechanism and defending the need, and those can be separated.**

Previews meet the need directly. Each option is a new Storybook story that uses the real components. Compared with Flip, both options exist at the same time, so swapping takes one frame instead of a reload. Refining works. No existing file changes, so there is no journal, no Put back and nothing to lose in an interruption.

What this gives up: seeing a variant inside the whole running app, and any help for teams without Storybook. Both are listed in the plan. Elena asked for approval on every content change. We ask once per ticket and show the source, because asking after each "2 px more" would teach people to click without reading. The boundary that matters is the restricted web view and the import rules.

### Removed from v1

Flip with its floating strip, global keys, journal and rules · drawn flows and the Proposed cell · definition cards · the hollow pick mark · prototype patches in tickets · the ask field's three modes · the term "assumed" · the `.git/groundwork/` folder · project settings during exploring.

---

## Round 2 (v2 → v3)

Section numbers refer to v3. Calls mean the same as in round 1.

### The five changes that answer most of the feedback

1. **The marks are gone.** A cell's last line now says who is speaking: a file, "Claude · cites" a file, "Claude · no code", you, or a colleague (3.2). There is nothing to learn, and "cites" does not sound like "proven".
2. **No letter keys.** Six kinds of key, then `⌘K` for every other action (3). This removes the conflicts inside designs and with VoiceOver, instead of adding exceptions.
3. **Groundwork no longer writes story files.** Real-component options are your existing stories with different properties and styles, applied in the app's own web view (3.4).
4. **Undecided items go one of two ways in the ticket:** "Ask first" if a person was asked, "Your choice" otherwise (6.1). Nobody is told to support both answers.
5. **Your reason is recorded as yours, or as not given** (3.2, 6.1).

### Findings about honesty and contradictions

| # | Finding | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| H1 | "Build so either answer fits" invites a needless abstraction | Theo, Sam, Marcus, Priya | MVP | Removed. For a waiting question, the builder does the rest and stops before it. |
| H2 | Open and Waiting need different defaults | Maya | MVP | She is right: "didn't get to it" is not "do not choose". One press moves a line to the other group. Priya would stop on every costly question; open ones head the list instead, so you see them before sending. |
| H3 | Send and exports can print a reason nobody held | Priya | MVP | The most important finding of the round. Claude's case is printed under Claude's name, beside your reason or "not given". |
| H4 | A rerun search cannot know that a new match is a sixth use | Priya | MVP | It now says "1 new match" and claims no more. |
| H5 | A Recheck count can read as zero before anything was checked | Sam | MVP | Live tickets are checked in the background, and the group shows how many are still being checked. |
| H6 | "Inferred" with an irrelevant line outranks an honest guess | Maya, Theo | MVP | Replaced by "cites". S4 measures how often the code supports the claim. |
| H7 | A scenario outcome looks better supported than its steps | Priya | MVP | The weakest step decides. |
| H8 | "Newest use" presents an inference as fact; a reformat or one stray copy misleads | Marcus, Theo | MVP | Now a count of uses added this year, ignoring bulk commits. |
| H9 | `.git/info/exclude` is an existing file | Jonas, Marcus | MVP | One folder that holds its own `.gitignore`. No file of yours changes. |
| H10 | "Resume in terminal" gives a shell to a session that may have read hostile text | Priya, Maya | Removed | A warning or a fork would keep the exit open. Activity already shows the work, and the ticket carries the result. |
| H11 | Finishing a check may delete the activity log | Elena | MVP | 90 days, independent of Check. |
| H12 | The state description of a design had no source | Aiko | MVP | Taken from the page where possible. Otherwise it says Claude wrote it. |
| H13 | Overlay text could appear as repo evidence | Elena | MVP | Never accepted as an anchor. |
| H14 | Path and secret rules were stated only for reads | Elena | MVP | One policy for every tool, including writes, old commits, branches and `CLAUDE.md` imports. |
| H15 | "One-time token" does not fit a tool installed once | Elena | MVP | Runs have tokens. The installed tool can only create a ticket that waits. |
| H16 | A picture can hold text too faint for you to notice | Elena | MVP | Flagged on Send and included in S7. |
| H17 | Losing the whole-app view was not listed in the plan | Jonas | MVP | Now stated in 15.3 as a real cost. |
| H18 | Quoted code may be months out of date | Priya | MVP | A repo with an old fetch shows its age. 5.1 says that an anchor is about your checkout. |
| H19 | S2 times small bugs but does not judge them; is waiting human time? | Marcus | MVP | The true cause must be among the columns in 7 of 10. Waiting counts. |
| H20 | "Stored as hers" assumes a pronoun | Coordinator | MVP | Neutral wording. |

### Do previews earn their place?

**The need does. The v2 mechanism did not.** Writing stories into the checkout exposed them to type checkers, test globs, other sessions and other browser tabs, and ran Claude's code in a live server. Containing all that would have taken a wrapper, a blocker, a parser and a cleanup step.

v3 turns it around. The option is a story you already have. Claude supplies property values and styles, which are data. Nothing is written, so most of Elena's, Maya's and Marcus's objections have nothing left to apply to. It also answers Jonas better in two ways: it can change what is **inside** a component, and he can nudge a value with the arrow keys instantly instead of waiting 15 seconds.

**What it gives up:** it cannot compose a new arrangement from real components. That is a sketch, or a story your own session writes and you paste as a link. S8 now runs in step 0 and measures how many real design choices this covers. Designs also move ahead of prototypes in the build order.

### Requests

| # | Request | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| Q1 | Every key belongs to the design while focus is inside it, with a way out | Jonas, Aiko | MVP | Only `⌥⌘` with an arrow is reserved. |
| Q2 | A switch for single-letter keys | Aiko | MVP | There are no letter keys left. The same switch now covers the other unmodified keys. |
| Q3 | Keys for next and previous decision | Maya | MVP | `[` and `]`. |
| Q4 | `⌘0` resets text size; pictures scale; Send and Check at 200% | Aiko | MVP | 12.4. |
| Q5 | Role, name and focus order in What differs; ranking; say when nothing matches | Aiko, Jonas | MVP | 3.4. |
| Q6 | Promise less when switching designs | Jonas | MVP | State and scroll position only. |
| Q7 | Nudge values without Claude, and put them in the ticket | Jonas | MVP | Falls out of the new mechanism. |
| Q8 | Built picture beside the chosen one | Jonas | MVP | From running Storybook, or pasted. You still judge. |
| Q9 | A VoiceOver user in S8; a design trial; speak whether Claude agreed | Aiko, Jonas | MVP | Sections 12.4, 13, 14. |
| Q10 | Changed since sent, and copy only the difference | Sam | MVP | An answer that arrives after Send had nowhere to go. |
| Q11 | Name the questions that depend on an unanswered one | Sam | MVP | On the Ask first line. |
| Q12 | Compare from where the branch left main | Sam | MVP | Otherwise other people's merges appear as decisions. |
| Q13 | A form of the export that an agent can read | Sam | MVP | One Export folder with a page for people, and text and pictures for agents. This also settles Maya's wish for one format. |
| Q14 | Several repos in Send and Check | Priya | MVP | Repo names in paths, one branch per repo. |
| Q15 | Pass on constraints from the session you came from | Maya | MVP | As editable request text, not under your name, because the app cannot verify that you said it. |
| Q16 | Which `CLAUDE.md`? | Maya | MVP | Yours, the repo's, and nested ones as folders are read. |
| Q17 | Explain a word inside a note | Theo | MVP | With a way back. Still no replies. |
| Q18 | Show the pick only after opening a cell for each option; or never by itself | Theo, Maya | Solved another way | It appears only when asked for or after you pick. One rule, harder to game. |
| Q19 | Say what a pasted reply does; age on waiting items | Theo, Sam | MVP | It becomes a row under that name. You still pick. |
| Q20 | First run should show the three kinds of cell | Theo | MVP | You disprove a wrong statement, which teaches the habit that matters most. |
| Q21 | From Check, open the branch's version | Marcus | MVP | Shown in the app. The editor button is off where versions differ. |
| Q22 | A cost figure before the first prototype | Sam | MVP | Our own test figure until you have history. |
| Q23 | Suggest whom to ask, from git history | Theo | Declined | The last person to touch a line is often the wrong person, and naming colleagues automatically invites awkward messages. |
| Q24 | Read-only MCP servers | Maya | Later | Unchanged from round 1. Maya accepts it. |
| Q25 | Controls for 300 people | Elena | Third gate | Unchanged. Elena accepts the gate. |

### Proposed cuts

| # | Cut | Proposed by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| X1 | Matches | Aiko, Sam, Theo | Cut | Marcus asked for it in round 1 and liked it, but his editor does the job exactly and one key away. |
| X2 | Letters for `N`, `W`, `M` | Priya | Cut, with all other letters | |
| X3 | Cropped pictures | Aiko | Cut | The whole picture, scaled, with its percentage. Jonas objected only to cropping when two designs have different structures. |
| X4 | Save as Markdown | Maya | Cut | Replaced by the single Export folder. |
| X5 | Preview files in the checkout | Marcus, Elena | Cut | See above. |
| X6 | Skills setting per repo | Sam | Setting cut, skills kept | They are simply listed for Claude to read. |
| X7 | The `groundwork` shell command | Elena | Kept | Maya and Marcus use it, it adds nothing to any screen, and its ticket waits for `⏎`. |

### Removed from v2

The four marks and their symbols · all letter keys · Matches · Preview files, their folder, approval step, import rules and cleanup · hold-to-peek and cropping · Resume in terminal · two of the five decision states · Record and Save as Markdown as separate things · "either answer fits".

---

## Round 3 (v3 → v4)

Two reviewers who had seen no earlier version, a fact checker and an outside evaluator, joined the eight. Everyone advised building a spike next, so this is the last edit. Section numbers refer to v4.

### The four judgment calls

| # | Question | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| J1 | System design has nowhere to put a schema, payload or interface | Outsider | MVP: **Shape** (3.4) | One new kind of row, not a new screen. Up to 40 lines of outline per option, differing lines marked, editable, sent in full and checked later. **Touches** lists the files and new parts each option involves, which covers "which components" without a drawing. |
| J2 | The MVP is five products | Outsider | The MVP now ends after step 2: Compare and Tickets | These prove or disprove the thesis. Check, Prototypes and Designs come after, each once its own spike passes. Multi-repo reading stays, because the app's read tool makes it nearly free. |
| J3 | Nothing measures what Check misses; the trial cannot show 30% | Outsider | S9 added. The trial is now a month alone, then five people, with three plain questions | A checker that misses things would make our main measure look good. We dropped the percentages, because so few tickets cannot support them. |
| J4 | Anthropic's confirmation blocks the trial and has no step | Outsider | Asked for in step 0. The first month needs nobody's permission. | If it is refused, Groundwork stays a personal tool. |

**Order after the MVP changed again.** v3 put designs before prototypes. Now it is Check, Prototypes, Designs: prototype comparison reuses the change placing built for Check, and it is one of the two examples that inspired the app. Jonas loses by this. Until then he can paste pictures as options.

### Contradictions and regressions

| # | Finding | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| G1 | Settled conventions are sent as "your choice" | Maya, Priya, Sam, Theo, Elena | Fixed | My mistake in round 2: merging states for the screen changed what the builder was told. **Follows the repo** is a state again, with its own heading. It is left out of the "made yourself" measure. |
| G2 | The weakest-step rule makes nearly every scenario "no code" | Priya, Marcus, Theo | Fixed | Your premise is **given**, new steps are **proposed**, and the rule applies only to claims about today's code. |
| G3 | Claude's statements in Check and scenarios show a bare file and line | Aiko, Maya, Priya, Theo | Fixed | Both now say "Claude · cites" or "Claude's steps". Touches and Follow the repo follow the rule too. |
| G4 | Undo and stop disappeared | Aiko, Marcus | Restored | Dropped by accident when the keys were cut. |
| G5 | A picked cause is sent as decided | Marcus | Fixed | "Likely cause. Confirm it first, with a failing test." |
| G6 | "Added this year" reads 0 every 1 January | Theo | Fixed | The last 12 months. |
| G7 | `.groundwork` could be a symlink or tracked | Elena | Fixed | Refused, and Copy ticket offered. |
| G8 | S7 passes before the app exists | Elena | Fixed | A harness first, then every app build. It must pass on the real app before you use it. |
| G9 | Check has no starting point for work on main | Sam | Fixed | The commit is recorded on sending. |
| G10 | "Sent" is undefined | Sam | Fixed | Claude Code, Copy ticket or Export. |
| G11 | "Passed" and "never looked" look the same on Send | Sam | Fixed | **Still open**. |
| G12 | A state with no story; the scope of a nudge; who owns the arrows | Jonas | Fixed | **No story**; every matching element in that design, never the token; focus moves to the values. |
| G13 | A sketch rejected on its focus order, which is never built | Aiko | Fixed | It becomes a Must hold. |
| G14 | "Every key belongs to the design" swallows `⌘K` and `⌘+` | Aiko | Fixed | The app keeps its `⌘` shortcuts. |
| G15 | "Live" tickets and recheck load | Priya, outsider | Fixed | On opening, before sending, and hourly at most for tickets that are not Done. Uncommitted edits count, and the branch is named. |
| G16 | Deleting a ticket versus a 90-day log | Elena | Fixed | Deleting removes both. |
| G17 | Bugs have no fallback in S2 | Marcus | Fixed | Below 7 of 10, causes are dropped. |
| G18 | "No symbols to learn", then ●, ✕, ? and ✓ | Outsider | Fixed | Words. |
| G19 | The pick is hidden, but Send shows suggestions | Outsider | Kept, and stated | You are about to leave that choice to an agent. |
| G20 | "All the keys you need" was not all | Outsider | Fixed | The table is complete, and `⌘K` lists the rest. |
| G21 | Disputed, Recheck and Check results are missing from the data | Outsider | Fixed | 9.4. |

### Facts corrected

| Finding | Change |
| --- | --- |
| `EndConversation` always stays | The expected tool list includes it, so runs do not stop for nothing. |
| Your `CLAUDE.md` would arrive twice, and auto memory would load | Memory loading is off. The app passes the text in the system prompt. |
| Session flags could not be combined as written | Three launch forms: new, continue, fork. |
| A usage-limit event exists | Used instead of guessing from error text. |
| The link opens only certain terminals, and needs registering | Both stated. The app falls back to Copy ticket. |
| Storybook addresses carry only simple values | Properties are sent as an event. |
| Blocking outside addresses breaks web fonts | **Blocked 2** · **Allow**. |
| `WKWebView` needs help with scrolling; WebRTC may escape blocking rules | Scroll events are forwarded, which S1 tests. Sketches run without scripts, so WebRTC cannot start. |
| `⌃⌘G` belongs to IntelliJ | You choose the hotkey at first run. |
| GPUI also runs on the web | Added. |

### Requests

| Request | Raised by | Call | Reasoning |
| --- | --- | --- | --- |
| Starting rows for ordinary decisions | Outsider | MVP | For, Against and Touches. The inspiring comment asked for pros and cons. |
| Cite a pasted document | Outsider | MVP, first to be cut | It uses the same check as code, and new technology otherwise has no evidence. |
| Copy patch | Outsider | Step 4 | One action, and it is yours to run. |
| Keep a process free for questions; budget `claude` memory | Outsider | MVP | 9.2 and 10. |
| A measure of who returns | Outsider | MVP | Now the first measure. |
| A Markdown record | Priya | MVP | It replaces the web page, which moves to later. |
| Name and age of people you wait for, on the list | Sam | MVP | One line. |
| Speak nudged values, Done and Stopped; What differs at Check | Aiko | MVP; Check in step 3 | One line each. |
| Ask a question in the first run | Theo | MVP | Asking is half of the idea. |
| Test sketch fidelity | Jonas | Declined | Sketches no longer claim fidelity or behaviour. |
| Actual-size pictures in the table | Jonas | Declined | They would not fit three to a row. `Space` shows actual size. |
| Easing in What differs | Jonas | Declined for now | A small gain, and step 5 may not be built. |

**Removed:** the exported web page · notifications · `●` and the check symbols · the fixed default hotkey · percentage targets for the trial · the open-questions section, whose points S2 and the first month answer.

---

## v4 → v5

This was not a review round. The user read v4, asked for six things, corrected a wrong constraint, widened the goal to a full IDE, and answered the open questions. Their words outrank every earlier decision here.

### Correction

**The ban on worktrees was a mistake.** It belonged to a different project and was passed into this design wrongly, together with a limit of one app stack for every repo. Much of v1 to v4 was shaped by it: overlay prototypes that never ran, refusing to run anything, and Storybook options that could not write files. All of that has been designed again. The number of running copies is now a per-repo setting.

### What the user asked for

| Request | Decision | Main trade-off |
| --- | --- | --- |
| Built-in agents | The app drives the user's own Claude Code over streaming JSON, with a native interface and hooks. | It depends on hooks behaving as documented (S3). An embedded terminal would have been simpler, but gives text instead of structure. |
| Multiplexing | One worktree per building ticket, a rack sorted by what needs you, and `⌘J`. | Setup cost and conflicts at merge. Recipes and trial merges answer them. |
| Diff viewing | Grouped by decision, every change placed once, live, editable, with comments to the agent. | Placing is Claude's work, checked only for completeness. |
| Verification upfront | Every Must hold gets a proof before the build. The app runs it, at the cheapest place that proves the point. New tests must fail first, then are sealed. | A weak but honest test still passes. |
| Phone | Our own page over the user's private network. | Needs Tailscale on both devices. |
| Memory | Short, evidenced rules, private by default, that retire or move to the repo. | One more place that steers agents, kept small on purpose. |
| A full IDE | Editor, terminal, run and navigation in the first release; debugger and pull request review in the second. | By far the largest risk: size. |
| A less boring look | Core samples, geological map colours, one loud pink. | Needs a designer's care to stay legible. |

### Answers that changed the design

| Answer | Effect |
| --- | --- |
| For the user and their team | Anthropic's answer, signing and updates have their own places in the build order. |
| Mac only, with the option to expand | A separate Rust core, and a portable toolkit. |
| Claude's permissions as already set up; assume full access | Our own allow, ask and never list was dropped before release. Four fences remain. Section 18.1 states plainly what full access risks. |
| Private network for the phone | Remote Control is out. Free text from the phone is off at first, because with full access it is worth a shell. |
| One running copy for the team's repo, many for the app itself | Proofs have four places to run. Every instance has its own profile from step 1. |
| Build the app with the app | Section 16: the switch, two installed versions, a recorded Claude, and an early date for the team's repo. |

### Earlier decisions now overturned

| Earlier | Now | Why |
| --- | --- | --- |
| Agents run only to inform a choice; Claude Code builds elsewhere (v1 to v4) | Agents build here | The user's request |
| AppKit (v1 to v4) | GPUI | The app is now mostly fast text. Running pages have a face of their own, so the web view's weakness matters less. In-process interface tests and other platforms count too. S1 can still reverse it. |
| "Your editor does this properly" | Editor, navigation and terminal are in the first release | Leaving for ordinary work is a gap |
| Prototypes as overlays, not run (v1 to v4) | **Try both**, in real worktrees that run | The reason for overlays is gone |
| Storybook options with changed values (v3, v4) | Options are real code, running | Simpler, and it shows the whole app |
| No writing to any file of the user's repo | Agents write in worktrees; the checkout is touched only on landing or by choice | Kept as good manners, not as a ban |
| Send, deep links, `.groundwork/` | Build | Nothing is handed over any more |
| "No terminal exit" for sessions (round 2) | Allowed for building sessions only | They have a shell already. Looking sessions still never get one. |
| Open questions, Export, sources, nudging | Removed or later | Copy ticket covers most of Export |

### Considered and not taken

| Idea | Why not |
| --- | --- |
| One shared checkout with locks on files | Drafted while worktrees were believed to be banned. Worktrees do the same with far less machinery. |
| Building on Zed's code from the start | It would give a full editor at once, but brings the GPL, a very large codebase and another product's shape. It is the named fallback. |
| Copying VS Code's panels | Four faces per ticket do the job and keep the ticket at the centre. |
| Turning on a sandbox for everyone | The user chose their own permissions. **Guarded** is a switch, offered first only for text from outside the team. |
| A background service that outlives the app | More machinery than the problem needs |

**Not reviewed yet.** The personas judged v1 to v3. Nobody has reviewed v5, and it is much larger.

---

## Round 4 (v5 → v6)

Eight new reviewers who had seen no earlier version, and a fact checker. All eight said "only if". They rated the core strong: built-in agents, several tickets, diffs and proof. Section numbers refer to v6.

### The largest changes

| # | Problem | Raised by | Call | Reasoning |
| --- | --- | --- | --- | --- |
| L1 | "Only the app can mark something proven" is false when a full-access shell can rewrite the app's files | Elena, Theo | Fixed: a signed journal, with its key in the protected Keychain. A changed entry is voided and says so. | One mechanism covers proofs, seals, approvals, picks, devices and rules. The claim is now exact: not "cannot be altered", but "cannot be altered unnoticed". |
| L2 | `-p` starts stricter than the user's terminal | Fact check | Fixed: the app passes the terminal's mode every time | The user asked for their own set-up. Leaving the flag out would have broken that silently. |
| L3 | The first release is too big | All eight | Three releases with different audiences: mine, ours, all of it. The first has three steps. | Phone and suggested memory move to the second. They act on tickets and proofs, and need those to be solid. The user's other four requests, and typed rules, are in the first. |
| L4 | Colleagues cannot answer, take over, or see why | Sam, Priya | One ticket file in the repo does all three | A decision record, a hand-over and a question are the same text. No server is needed. |
| L5 | Visual decisions leave the app | Jonas | **Try both**, live and flipped in place, is in the first release | It is also one of the two examples that started the project. Component stories make it work where only one full app can run. |
| L6 | No place for work without decisions | Maya, Marcus | A plain session that can become a ticket; **I'll build it** | Without this, the app would be ceremony for half the day. |

### Contradictions

| Finding | Raised by | Now |
| --- | --- | --- |
| "Your checkout stays yours", yet agents could build in it | Aiko, Maya, Theo | Agents never work in your checkout. The option is gone. |
| Retry shown as both Stuck and Building | Aiko, Jonas, Marcus, Maya, Priya, Sam, Theo | The picture is consistent. |
| Can a ticket be Ready or landed without proof? | Priya, Maya, Theo | Ready counts missing proofs. **Land anyway** exists and is recorded in the pull request. |
| Ready against which main? | Aiko, Sam | Ready means that nothing is left to do. Land checks against today's main. |
| "No other panels" | Jonas, Maya, Theo | Four fixed entries in the rack, and Activity inside Run. |
| Tests written from Shape before Shape exists | Aiko, Maya | Both are in step 2. |
| Tests "done" in one table, later in another | Aiko, Jonas, Marcus | **Run test** is in the first release. The separate list is gone. |
| The switch needs proof before step 2 | Sam | Step 1 has commands as proofs. |
| Spikes without a step, or needing an app that does not exist | Marcus, Maya, Priya, Sam, Theo | Every spike has a step. S1 uses a throwaway window, S4 a script. |
| "Your word" looks like a passed run | Marcus, Theo | Drawn with your initial cut out. |
| Phone "Ask" is free text | Aiko, Elena, Priya | The phone has no free text. |
| A flaky proof | Marcus | **Flaky · 3 of 5**, never proven. |
| Inbox shows reviews before reviewing exists | Marcus, Maya, Priya | Both come in step 4. |
| Exact navigation in Ruby | Marcus, Priya | Results say what they miss. S5 measures it. |
| Logs a looking session cannot read | Maya | You paste them. Named MCP servers for looking come later. |

### Facts corrected

The permission mode, on start and on resume · trust for project rules · the Stop hook, no longer used, since the app simply sends the next message · hook timeouts · snapshot timing, now measured · clone timing, now measured · file times for warm Rust builds · folding and several cursors exist in the kit · accessibility limits of its editor · interface tests do not check speech · Tailscale reaches everyone on the network and publishes the Mac's name · passkeys sync, and may use a passcode · notifications need the Home Screen.

### Accepted, smaller

Model and effort per ticket, skills and commands, bringing in a terminal session (Maya) · estimated and remaining usage, a cap per ticket, place in the queue (Sam, Maya) · **Open in my IDE** and plain breakpoints before Watch (Marcus, Theo) · help when **Stuck**, and Explain on anything (Theo) · what each proof would not catch (Theo) · pull request as the default way to land (Theo) · before and after pictures (Jonas) · files that can run code listed first in the diff (Elena) · Guarded covers what the app runs, and is offered for any text you did not write (Elena) · release signing away from agents (Elena) · a paired session for all phone requests (Elena) · records rechecked after landing (Priya) · a **Network lost** state, a question-by-question reading of tables, high contrast, contrast floors, keyboard routes, a VoiceOver tester for every release (Aiko) · reasons in the pull request description, so a squash merge keeps them (Sam).

### Visual identity

Upright cores · texture by ink coverage, coarse at small sizes · ticket colours clear of pink and of the diff · names identify, colour helps · a neutral slate for dark · pink as a mark or block, never text · no condensed small labels · high contrast as a complete third version. Raised mostly by Jonas and Aiko.

### Declined or postponed

| Request | Raised by | Call | Reasoning |
| --- | --- | --- | --- |
| A debugger in the first release | Marcus, Aiko, Theo | Second release, with **Open in my IDE** in the first | An honest hand-off costs a day. A debugger costs a step. |
| Reviewing in the first release | Maya, Priya, Sam, Jonas, Elena | Second release, first step | It belongs with the team's arrival. It is thin on purpose. |
| Staged migrations, tickets over several repos | Priya | Third | Both change what a ticket is. They need experience first. |
| Stacked pull requests | Maya, Priya | Not planned | **On top of it** was removed too. Stacks break under squash merging, and **After it** covers most cases. |
| Recordings of each option | – | Removed | Jonas is right that a recording cannot be felt. Stories replace them. |
| Dropping scenarios altogether | Jonas, Marcus | Kept as ordinary questions | The separate step view is gone. The question "what if the worker dies?" stays. |
| The 12-month count, find by meaning, colour nudging, the global hotkey, tinted Dock icons, **Disprove**, separate **Correct** and **Write** | Several | Removed or third release | Priya and Theo liked the count. It is a small loss for one less thing to explain. |
| Following changes into production | Priya, Elena wanted it cut | Cut | A product of its own. |
| Capturing a ticket from the phone | Sam | Postponed | It is free text. It comes back only with the rest of typing on the phone. |

**The limit of this round.** Performance, Fun and most of Usability can now be raised only by a working product. The next useful evidence is S1 to S4, not another review.

---

## Round 5 (v6 → v7)

A confirming round. Every score rose or held, nobody asked for another revision, and all eight said to start step 0. These are line fixes.

| Fix | Raised by |
| --- | --- |
| **The signed journal is designed in full and placed in step 2:** release-only signing identity, who may write, hardened runtime, settings signed too, what an entry covers, crash and restore, and an exact meaning for "proven" | Elena |
| The installed app is signed on a build service from step 2, not step 4. This closes the gap between S6 and the old text. | Maya, Elena |
| **Guarded:** may write only its branch's part of `.git`, blocks credential folders, says plainly that Docker is outside, and is no longer offered for text from your own team | Elena, Sam |
| Quick proofs each turn. Whole-app proofs only when those pass and the agent says it is finished. | Marcus, Maya |
| A passed proof being rechecked stays solid. A yes survives a merge unless the picture changed. | Maya |
| A test that was flaky before the build does not hold back Ready. Stuck also counts repeated failing commands. | Marcus, Theo |
| Records are tied to the landed lines, and can be kept for tickets landed earlier | Priya |
| Ticket files read **from file**. Hand over includes unfinished changes, and the sender's copy stops. | Elena, Sam |
| **Try both:** What differs is back, as text. Press to switch as well as hold. "The other" is defined for three options. The option's agent writes the stories. Narrow and keyboard-only are back. | Aiko, Jonas |
| **Wipe** kept, off by default | Mockup |
| **After it** can start from the other branch once that is Ready | Sam |
| Sessions brought in get a copy of loose changes. Edits from another IDE count as yours. The cap is set on the Build screen. | Maya, Marcus, Sam |
| Dummy secrets in S4, S5 split, 30 seconds everywhere, a fuller S1, and every feature assigned to a step | Marcus, Maya, Priya, Sam, Theo, Aiko |
| Face ID for a yes as well as a pick | Elena, Priya |

**Decided against**

| Suggestion | Raised by | Why |
| --- | --- | --- |
| Follow-up questions in Explain | Theo | It would become a chat. A word inside the answer can be explained. |
| Click an element to comment, half-speed replay, token names | Jonas | Good, but new features. They wait for the first real use of Try both. |
| Subagents and context use in Activity | Maya | Postponed until S3 shows what the stream reports. |
| Any promise that proof tools are honest | – | Reinstalling dependencies and stopping leftover processes narrows the gap. The plan says what remains. |

**Open for the user:** the phone and learning memory are in the second release. Every reviewer agrees with the order, and every reviewer says the user should confirm it.

---

## v7 → v8

The user found v7 and its mockup too complex, too flat and too wordy, and sent Bento as inspiration. v8 keeps the engineering and simplifies the product around it. PLAN.md went from about 10,000 words to under 5,000.

### Dropped or merged

| v7 | v8 | What is lost |
| --- | --- | --- |
| Rack, cores, textures, ticket colours, survey look | Overview of live cards, and a segmented ring | A look nobody else has. The ring shows how many lines are proven, not that a line is decided or built. |
| Decided, Built, Proven table | Agent transcript, with Done when beside it | One row that shows a decision, its code and its proof together. Changes still groups code by decision. |
| Must hold, proof, Ready | **Done when** | Nothing important |
| Option table with rows you add | A question with its answers in the transcript | Asking one new question of every option at once. You can type a question back, but the answer is a message, not a row. |
| Claude · cites, proposed, no code | A file beside the claim, or **No source** | The difference between "does not exist yet" and "not supported" |
| Spread, Shape, Touches, Explain, Go to reason | **Used in 3 places**; fields shown as code; a note about shared files; **Explain**; **Why?** | Only the names |
| Settled, Left to Claude, Made without you | **Decided**, with its source, and **By Claude** | Whether you passed on a choice or never saw it |
| Look, Build, Land, Talk | **Start**, **Build**, **Open pull request**. A ticket without Done when is the plain conversation. | Nothing important |
| Try both, flip, Wipe | **Compare**, held or tapped. Wipe is gone. | Dragging a divider |
| Recheck, Catch up, overlap, Conflicts | Plain sentences on the card, and **Update** | A single count of decisions whose evidence has changed. Kept decisions still say when their lines change. |
| Guarded | **Sandbox** | Nothing |
| Recipe | **Setup** | Nothing |
| Core and supporting changes, boilerplate | **Look closely**, then by reason, then **Routine** | Order inside a group |
| Accept on each change | Gone. Revert and comment remain. | Marking progress through a large review |
| I'll build it | Gone as a command. Write in Code; the checks still run. | An explicit path for building without an agent |
| Opening tabs side by side | Kept for agents only, because the user asked to control several at once | Two tabs of the same ticket side by side |
| Separate signed-journal, hook and data sections | A few lines each | Detail. v7 in `versions/` remains the reference for whoever builds these parts. |

### Reversed

- **Chat as the main view** was refused in every earlier version, for fear that the table would wither. The user prefers it, and Done when now does the table's most important job: it stays put while the transcript moves.
- **The visual identity** drawn from geology is replaced by the native Mac look the user asked for. Bento shows that a custom-drawn app can achieve it. S1 now has "taken for a native app" as a pass mark, with AppKit as the fallback.
- **Cards** were ruled out in v5 and are now the home screen.

### Kept

Worktrees, one setup per repo, checks run by the app, tests written first and locked, flaky handling, the signed journal, the user's own permission mode, the phone's limits, spikes and releases. The phone and suggested memory stay in the second release, still to be confirmed by the user.

**Not reviewed.** The personas judged v1 to v7. Nobody has reviewed v8.


## v8 → v9 (2026-12-24)

The user asked what was missing for an all-encompassing IDE, was offered six gaps, and chose all six.

| Added | Where | Why there |
| --- | --- | --- |
| Shaping an idea | In the ticket, before Build | It was the product's original purpose, and v8's shortening had hidden it. No new screen. |
| Proof you can see | Click a tick in Done when | A tick alone asks for trust. The recording illustrates; the check decides. |
| Pointing at the running app | Run tab | The fastest way to say which thing you mean. Exactness in server-rendered pages is unproven (S12). |
| Staying until merged | The same card | CI, review and conflicts are part of the work |
| Catch up | Overview | New. Nobody had proposed it before. |
| Usage and access | Status bar | With several agents, both need to be visible without looking for them |

**Still left out:** marketplace, other agents, completion while typing. The debugger stays in the second release.
**Cost:** the first release grows. Pointing (step 3) is the first to move out if time runs short. No reviewer has seen v8 or v9.


## v9 → v10 (2026-12-24)

**Added at the user's request:** a glossary that agents fill by suggestion and a person confirms (7.2).

- **Beside Rules, not a new screen.** It is a side feature, and both are things agents are told.
- **In the repo, unlike rules.** Words belong to the project; habits belong to a person. The pull request gives a second pair of eyes.
- **Looked up, not sent whole.** A long glossary in every prompt would cost tokens and attention.
- **Capped at three suggestions per ticket.** Otherwise confirming becomes a chore and people approve without reading.
- **Seeded from existing docs.** Checked on 2026-12-24 by heading search only: about 20 documents in the team's repo have a section of terms. Their content was not read.


## v10 → v11 (2026-12-24)

**Added at the user's request:** a way to explore a codebase and generate or refresh its glossary (**Find words**), followed by a one-at-a-time review.

- **No "add all".** The user wants a person to confirm each word. Showing the source beside each one makes that quick.
- **"Changed since last time"** makes looking for new terms cheap enough to repeat.
- **Read-only and stoppable,** using the same exploring session as shaping.
