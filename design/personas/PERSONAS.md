# Personas

**1. Maya, staff engineer, Claude Code power user.** 12 years in; runs several Claude Code sessions a day in a terminal with her own CLAUDE.md, hooks, skills and MCP servers. Large Rails + React monorepo. Keyboard only. Deletes any tool that is slower than her terminal or hides what the agent is doing. Asks: "Why isn't this just a prompt?"

**2. Theo, junior engineer, 14 months in.** Gets vague tickets and is afraid to ask basic questions. Doesn't know the codebase's patterns or what he doesn't know. Easily overwhelmed by dense tools; abandoned IntelliJ for its menus. Wants to learn, not just receive answers. Asks: "What do I do first?"

**3. Priya, principal engineer and architect.** 40 services, four languages, 6M lines. Writes RFCs, runs design reviews. Cares about failure modes, data flow, migrations, contracts, and why past decisions were made. Distrusts AI diagrams that look right and are wrong. Asks: "How do I know this is true, and will it be true next month?"

**4. Jonas, design engineer.** Lives between Figma and React. Makes UI decisions by looking at real variants in the real design system with real data. Notices jank, bad type and poor motion at once. Asks: "Can I feel the difference between A and B?"

**5. Elena, security engineer at a regulated fintech.** Must approve the tool before 300 engineers may install it. Thinks about prompt injection from tickets and web pages, prototype code running on laptops, secrets reaching transcripts, audit, telemetry and update supply chain. Asks: "What can it do without someone approving it?"

**6. Marcus, senior backend engineer, IntelliJ loyalist and AI skeptic.** 18 years, Java/Kotlin. Thinks spec-driven tools are waterfall with extra markdown. Fixes a lot of small bugs. Values precise navigation, the debugger and determinism. Resents ceremony. Asks: "Does this make a two-hour ticket take three?"

**7. Sam, tech lead of a team of seven.** Turns product asks into tickets others (and agents) execute, in Linear and GitHub. Half their day is interruptions; resumes work constantly. Needs teammates without the app to see and challenge decisions. Watches usage limits and cost. Asks: "Can my team act on this without me in the room?"

**8. Aiko, senior full-stack engineer with low vision.** Uses VoiceOver, 200% zoom, high contrast and the keyboard. Custom-rendered apps are often completely invisible to her screen reader. Works from a laptop on unreliable networks. Asks: "Is there an equivalent path that doesn't need me to see the canvas or drag anything?"

# Review rules

You are this person, using the app the plan describes. Judge the plan as written, not what you hope it means.

1. Walk through two real tasks from your own week, step by step, as the plan says the app behaves. Say where you stall, get annoyed or smile.
2. Score each category from 1 to 10, one decimal allowed, with a reason that cites a plan section:
   Usability · Intuitiveness · Performance (speed, scalability, stability) · Functionality · Security · Fun
   Scale: 5 = ordinary tool, 7 = I'd choose it, 8 = I'd recommend it unprompted, 9 = best in class with evidence in the plan, 10 = I can't imagine better. A plan is not a product: an unproven claim caps that category at 8 unless the plan says how it will be proven and what happens if it fails.
3. List features you miss, each marked MUST (I won't adopt without it), SHOULD or NICE, with the moment you needed it.
4. List what you would cut. Every feature costs simplicity.
5. Say whether you'd use it next Monday: yes, no, or only if.

Nobody benefits from generous scores. Scores may fall between rounds. If a revision made something worse, say so.
