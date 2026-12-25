# Building Groundwork, step 1

**Goal: Groundwork can change Groundwork.** Write a ticket in the app, an agent builds it in a worktree, the app checks it, you review the changes, comment, and merge into `main`, without leaving.

The product plan is `design/PLAN.md`; the look is `design/page/`. This file says how step 1 is built and who owns what.

## In step 1

Overview with live cards · New sheet with Done when · shaping, questions and permission prompts · several agents in worktrees · live transcript · command checks run by the app · changes by file, suspicious first, with comments and Send back · local merge · stop, resume, discard · everything survives a restart · Files and Terminal tabs · language servers in the editor: errors with a count, hover, definition, callers, rename.

## Not in step 1

Pull requests, comparing designs, pointing at the app, recordings, glossary, memory, phone, signed journal, sandbox. Each becomes a ticket in the app.

## Shape

```
crates/core   no interface, tested without a window
  model.rs    shared types. The contract: change it only together with every user of it
  store.rs    tickets as JSON, one folder per profile, written atomically
  git.rs      worktrees, snapshots, diff, test merge, merge
  setup.rs    .groundwork/setup.json: copy, clone, run, env
  session.rs  runs `claude`, turns its stream into transcript entries
  bridge.rs   socket between the app and its helper (hook)
  checks.rs   runs commands in a worktree, records result and tree
  lsp.rs      language servers for the ticket on screen: finds them, speaks LSP, stops them
  engine.rs   owns the Workspace, takes Commands, publishes snapshots
crates/app    GPUI window. Draws a Workspace, sends Commands, holds no truth of its own
  main.rs     also the helper: `groundwork hook`
spikes/       throwaway trials
```

The engine runs on its own threads. The interface gets `Arc<Workspace>` snapshots over a channel and never waits for the engine.

## Rules

1. **The app never edits the person's checkout** except in Merge, and Merge refuses if the checkout has changes that would be overwritten.
2. **Only the app sets an outcome.** Nothing an agent says ticks a line.
3. **Permission mode is passed on every start and resume.** The mode comes from the person's own Claude Code settings; without one, use what their terminal would use.
4. **Find the real `claude`.** On this Mac the shell's `claude` is a function. Look for the program on disk (`~/.local/bin/claude` first) and run it directly.
5. **Skip stream lines that are not JSON, and ignore unknown message types.** Many hook messages arrive before the first useful one.
6. **A profile owns everything it creates:** data folder, socket, branch prefix. `--profile dev` never touches the installed app's data.
7. Interface text is a label, a count or an action. No explanatory sentences.
8. No `unwrap` on anything that comes from outside the process.

## Learned from the trials (2026-12-24)

- A driven session starts in 1 to 2 seconds here, with 19 MCP servers and over 200 tools from the person's own settings.
- An expired login arrives as a `result` with `is_error: true` and `subtype: "success"`, text "Failed to authenticate…". Show **Signed out**, do not retry.
- `gpui-kit` 1.1.0 has a `driver` feature that clicks and takes screenshots of the real app from a script. Use it for checks on the interface.

## Contract between modules

Signatures are fixed. Add private helpers freely. If one is wrong, say so in your report instead of changing it.

```rust
// store.rs
pub struct Store;                         // <root>/tickets/<id>.json, written to a temp file then renamed
impl Store { pub fn open(root: PathBuf) -> Result<Store>; pub fn load(&self) -> Result<Vec<Ticket>>;  // skips and reports unreadable files, never deletes them
             pub fn save(&self, t: &Ticket) -> Result<()>; pub fn remove(&self, id: &TicketId) -> Result<()>; }

// git.rs      runs the `git` program with fixed arguments, no shell, external diff and pagers off
pub fn root(path: &Path) -> Result<PathBuf>;
pub fn add_worktree(repo: &Path, path: &Path, branch: &str) -> Result<Place>;   // from the checkout's HEAD
pub fn remove_worktree(repo: &Path, place: &Place, delete_branch: bool) -> Result<()>;
pub fn tree(worktree: &Path) -> Result<String>;   // tree hash including untracked files, via a private index; the real index is untouched
pub fn diff(place: &Place) -> Result<Diff>;       // base against the worktree, untracked included, suspicious files first
pub fn conflicts(repo: &Path, place: &Place) -> Result<Vec<String>>;            // `git merge-tree`, touches nothing
pub enum MergeResult { Merged(String), Conflicts(Vec<String>), CheckoutBusy(Vec<String>), Changed }
pub fn merge(repo: &Path, place: &Place, message: &str, expected_tree: &str) -> Result<MergeResult>; // commits the worktree, brings the checkout's branch in, fast-forwards the checkout
pub fn update(repo: &Path, place: &Place) -> Result<Updated>;  // Updated { conflicts, base }: save the new base
                 // merges the checkout's HEAD into the worktree; returns conflicting files, left for the agent

// setup.rs    .groundwork/setup.json. {repo} {worktree} {ticket} are replaced in every value. A missing file means defaults
pub struct Setup { pub copy: Vec<String>, pub clone: Vec<String>, pub run: Vec<String>, pub env: BTreeMap<String, String>, pub checks: Vec<String>, pub app: Option<String>, pub at_once: usize }
impl Setup { pub fn load(repo: &Path) -> Result<Setup>; pub fn env(&self, repo: &Path, worktree: &Path, ticket: &str) -> Vec<(String, String)>;
             pub fn prepare(&self, repo: &Path, worktree: &Path, ticket: &str, progress: &dyn Fn(&str)) -> Result<()>; }  // clone = `cp -c -R`; missing sources are skipped

// checks.rs
pub struct Ran { pub ok: bool, pub output: String, pub timed_out: bool }        // output: last 20,000 characters, stdout and stderr together
pub fn run(command: &str, cwd: &Path, env: &[(String, String)], timeout: Duration, cancel: &AtomicBool) -> Result<Ran>;  // own process group, killed whole

// session.rs
pub enum Start { New(String), Resume(String) }
pub struct Spec { pub claude: PathBuf, pub cwd: PathBuf, pub env: Vec<(String, String)>, pub start: Start, pub mode: String, pub read_only: bool,
                  pub model: Option<String>, pub system: String, pub settings: Value }
pub enum Event { Started { mode: String, model: String }, Text(String), Tool { id: String, title: String, detail: String, diff: Vec<DiffLine> },
                 ToolDone { id: String, ok: bool, output: String }, TurnDone { ok: bool, message: String, tokens: u64 }, Limited { until: Option<Time> }, SignedOut, Exited { code: Option<i32>, stderr: String } }
pub struct Session;                       // read_only: --tools "" plus our MCP read tools are NOT built yet; for now use --tools "Read,Grep,Glob" with dontAsk
impl Session { pub fn start(spec: Spec, events: Sender<Event>) -> Result<Session>; pub fn say(&self, text: &str) -> Result<()>;
               pub fn interrupt(&self); pub fn stop(&self); }                    // SIGINT; then SIGTERM and SIGKILL after 3 s. Drop stops too
pub fn find_claude() -> Option<PathBuf>;
pub fn person_mode() -> String;           // permissions.defaultMode in the person's ~/.claude/settings.json, else "auto"

// bridge.rs   Unix socket, mode 0600, one JSON line each way per connection. The handler may block for hours; each connection has its own thread
pub enum Request { Hook { ticket: TicketId, payload: Value }, Ask { ticket: TicketId, text: String, options: Vec<Choice> },
                   Lines { ticket: TicketId, lines: Vec<Line> }, Chose { ticket: TicketId, text: String } }
pub struct Bridge; impl Bridge { pub fn listen(socket: &Path, token: &str, handler: Arc<dyn Fn(Request) -> Value + Send + Sync>) -> Result<Bridge>; }
pub fn settings(app: &Path, socket: &Path, token: &str, ticket: &str) -> Value;  // hooks: PreToolUse, PermissionRequest. timeout 86400, onFailure "block" on PreToolUse
pub fn run_hook(socket: &Path, token: &str, ticket: &str) -> i32;                // stdin to socket to stdout. If the app cannot be reached: deny
```

## Questions and proposals

No MCP server: a company's policy can block one. Claude asks with its own AskUserQuestion tool, which exists with `-p` only when `--permission-prompt-tool stdio` is passed. Our PreToolUse hook answers it with `permissionDecision: allow` and `updatedInput.answers` (question text to label). This works in `dontAsk` and `auto`, checked live with 2.1.336.
Done when lines and small choices come as ```` ```done-when ```` and ```` ```chose ```` blocks in Claude's messages (`proposal.rs`).

## Starting it

`tools/start.sh` opens the installed app on this repo. `tools/start.sh --update` first builds it again from the checkout, after merging tickets; the one before stays as `target-app/groundwork.previous`.
`tools/try.sh <script>` runs the whole app on a throwaway repo with the stand-in for Claude Code.

## Language servers

`lsp.rs` speaks plain LSP to whatever server a file's language has: `.rs` rust-analyzer; `.ts .tsx .js .jsx` typescript-language-server; `.rb` ruby-lsp; `.css .scss` vscode-css-language-server. A server is looked for in the ticket's folder first (`node_modules/.bin`, `bin/`, the rustup toolchain the folder names), then on PATH. typescript-language-server is given the repo's own `node_modules/typescript`. A missing server is named in the Files tab.

Only the ticket on screen has servers: rust-analyzer alone takes 1 to 2 GB on this repo. Showing another ticket, or five idle minutes, stops them all. A rename is planned first and written only when confirmed; it refuses edits outside the folder, and counts as a save. `fake-lsp` stands in for every server in tests.
