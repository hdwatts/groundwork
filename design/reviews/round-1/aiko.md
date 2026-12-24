# Aiko, round 1

| Category | Score | Reason |
| --- | --- | --- |
| Usability | 5.0 | §3.1 and §4.3 bind `⌃⌥Space` and `⌃⌥←/→`, which are VoiceOver's own keys. No text size control anywhere. |
| Intuitiveness | 6.6 | One table for four jobs (§1.2) is easy to hold in my head. Focus after a pick (§3.2) is unspecified. |
| Performance | 6.5 | Good budgets (§10) and saved partial work (§11), but nothing measured with VoiceOver on, and every reconnect is manual. |
| Functionality | 6.2 | Code decisions work for me on paper. UI decisions (§3.4) do not. |
| Security | 7.6 | No shell, no network, exact text shown before sending (§12). It admits there is no OS sandbox. |
| Fun | 6.3 | 140-character cells (§1) are a joy to listen to. Blink and flip aren't for me. |

## Task 1: duplicate rows in invoice import, on a train

**Opening.** I press `⌃⌥Space`. With VoiceOver's default modifier, that is VO-Space, "activate this item". Either the app takes my click command everywhere on the Mac, or the panel never opens. Rebindable, but I hit this first.

**Waiting.** "Pending cells show a quiet pulse" (§10). I hear nothing. Cells arrive one at a time (§9.3), and the plan doesn't say whether I am told, whether every cell interrupts me, or whether my cursor stays put.

**The table.** This is where I smile. Real row and column headers, and each cell speaking its basis, "code, email_job line 12" (§12). That beats scrubbing through a chat transcript. `◆` naming its deciding row is one short sentence to hear.

**Spread.** Excerpts are `NSTextView` (§9.1), so I should be able to read by line. But the pattern is shown by a bar and by dimming the rest (§3.3). Dimmed code at my contrast needs is missing code, and the bar isn't said to be spoken.

**Picking.** I press `2`. The column widens, others fold, the next decision "slides in" (§3.2). Where is my cursor? Did it take?

**Tunnel.** The network drops. Finished cells are saved, and reading, picking and copying work offline (§11). Good. But I press Retry each time, and a row asked offline has no stated fate.

**Send.** One screen of plain text, built from my picks, filled in but not submitted (§6). My favourite screen.

## Task 2: inline error or toast on a settings form

Four states by two sketches: eight cells, each "[picture]" (§3.4). VoiceOver will say "image" eight times. At 200% the pictures are cached bitmaps, so they blur or need opening one by one.

`Space` opens a live sketch. If the HTML is semantic, I could Tab through it, the best design review I've ever had. The plan never asks for semantic HTML.

Then I'm stuck:

- **Blink** (`B`, held) is a purely visual comparison. There is no list of what differs.
- **Changing an element** needs an `⌥`-click. §12 promises "every action has a key", but no key is given for choosing an element inside a sketch.
- **Definitions** need a `⌘`-click (§3.3), and **Check** says "drag files in or out" (§7).
- **Flip** uses VO-Left and VO-Right, my basic navigation keys, on a floating strip I may not be able to reach. Unlike the panel hotkey, these aren't described as rebindable.

The rows are empty, one, many, error. Never "keyboard focus" or "200% text", so inaccessible forms ship faster.

## The promise and the proof

The accessibility paragraph in §12 is better than most vendors manage. It has no spike, budget or test. §9.1 credits AppKit's accessibility to "standard controls", then says the table is a **custom** grid. Worse, if S1 fails, the fallbacks are cached layers and Metal text (§13), which could erase the app from my screen reader while S1 passes. The trial (§14) includes no assistive technology user.

## Missing

- **MUST: default hotkeys that avoid `⌃⌥`**, all rebindable. *First keystroke; flipping.*
- **MUST: a text equivalent for sketches.** Each state gets a short description, and blink gets a "what differs" list, computed from the two pages where possible. *Eight "images".*
- **MUST: keyboard paths for element selection, definitions and moving files.** *Stuck in the sketch.*
- **MUST: text size with `⌘+`/`⌘-` to at least 200%**, with the table reflowing to one option at a time, and Increase Contrast honoured so nothing is only dimmed. *Reading the spread.*
- **MUST: defined focus and announcements.** Cursor never moves on arrival; one summary such as "Redis row, 2 answers"; picks confirmed aloud. *After `2`.*
- **MUST: VoiceOver in S1's pass bar and every fallback**, plus an automated accessibility check and a tester who uses it daily. *Before trusting any of this.*
- **SHOULD: automatic resume and queued questions after a dropout.** *Tunnels.*
- **SHOULD: "Keyboard" and "Large text" as sketch states.** *Choosing the form.*
- **SHOULD: a toggle instead of holding `B`.**
- **NICE: a linear view** for long tables.

## Cut

- **Flip** (§4.3). Most risk, fewest tickets, by the plan's own words, and unusable for me.
- **Animated scenario replay** (§3.5). The ordered list with "stops at step 4" is better for everyone.

## Next Monday?

**Only if** the hotkeys change and the table is proven with VoiceOver. Then I'd use it for backend decisions. For UI decisions, no, until sketches have words and keys.
