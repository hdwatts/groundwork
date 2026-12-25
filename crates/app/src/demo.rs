//! A backend made of sample data, for design work and tests. Agents progress on a timer.

use async_channel::Sender;
use groundwork_core::engine::Backend;
use groundwork_core::model::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct Demo {
    inside: Mutex<Inside>,
    out: Sender<Arc<Workspace>>,
}

struct Inside {
    ws: Workspace,
    /// What each agent does next.
    script: HashMap<TicketId, VecDeque<Step>>,
    diffs: HashMap<TicketId, Diff>,
    made: usize,
    /// Everything the interface sent, for tests.
    sent: Vec<Command>,
}

#[derive(Clone)]
enum Step {
    Tool(&'static str),
    Fail(&'static str, &'static str),
    Say(&'static str),
    Prove(usize, &'static str),
    Ask(&'static str, [(&'static str, &'static str); 2]),
}

pub fn now() -> Time {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Demo {
    /// `large` adds a ticket with a 5,000 entry transcript and a 5,000 line diff.
    pub fn new(out: Sender<Arc<Workspace>>, large: bool) -> Arc<Demo> {
        let mut inside = sample();
        inside.ws.roll_up();
        if large {
            add_large(&mut inside);
        }
        // For looking at the sheet: `--demo --trust`.
        if std::env::args().any(|a| a == "--trust") {
            inside.ws.trust = Some(setup_commands());
        }
        let demo = Arc::new(Demo {
            inside: Mutex::new(inside),
            out,
        });
        demo.publish(&demo.lock());
        demo
    }

    pub fn run(self: &Arc<Self>, every: Duration) {
        let demo = Arc::downgrade(self);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(every);
                let Some(demo) = demo.upgrade() else { return };
                demo.tick();
            }
        });
    }

    pub fn tick(&self) {
        let mut inside = self.lock();
        let Inside { ws, script, .. } = &mut *inside;
        let mut spent = 0;
        for t in &mut ws.tickets {
            if t.busy() {
                step(t, script.entry(t.id.clone()).or_default());
                t.tokens += 2_300;
                spent += 2_300;
            }
        }
        ws.usage.tokens += spent;
        ws.roll_up();
        if spent > 0 {
            self.publish(&inside);
        }
    }

    #[cfg(test)]
    pub fn sent(&self) -> Vec<Command> {
        self.lock().sent.clone()
    }

    #[cfg(test)]
    pub fn edit(&self, change: impl FnOnce(&mut Workspace)) {
        let mut inside = self.lock();
        change(&mut inside.ws);
        inside.ws.roll_up();
        self.publish(&inside);
    }

    fn lock(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn publish(&self, inside: &Inside) {
        self.out.try_send(Arc::new(inside.ws.clone())).ok();
    }
}

impl Backend for Demo {
    fn send(&self, command: Command) {
        let mut inside = self.lock();
        inside.sent.push(command.clone());
        inside.apply(command);
        inside.ws.roll_up();
        self.publish(&inside);
    }

    fn diff(&self, ticket: &TicketId) -> anyhow::Result<Diff> {
        {
            let mut diff = self.lock().diffs.get(ticket).cloned().unwrap_or_default();
            diff.tree = format!("tree-of-{ticket}");
            Ok(diff)
        }
    }
}

impl Inside {
    fn apply(&mut self, command: Command) {
        if let Command::New {
            request,
            done_when,
            shape,
        } = command
        {
            self.made += 1;
            let id = format!("new-{}", self.made);
            let mut t = ticket(
                &id,
                title(&request),
                if shape {
                    State::Shaping
                } else {
                    State::Working
                },
            );
            t.status = if shape { "Shaping" } else { "Starting" }.into();
            t.thinking = shape;
            t.done_when = done_when;
            t.transcript = vec![Entry::You(request.clone())];
            t.request = request;
            let steps = if shape {
                VecDeque::from([
                    Step::Tool("Read 18 files"),
                    Step::Tool("Searched for “account”"),
                    Step::Ask("Who is it for?", [("Everyone", ""), ("Admins only", "")]),
                ])
            } else {
                generic(t.done_when.len())
            };
            self.script.insert(id, steps);
            self.ws.tickets.push(t);
            return;
        }
        if let Command::Split(id, parts) = &command {
            let Some(ix) = self.ws.tickets.iter().position(|t| t.id == *id && !t.is_parent()) else {
                return;
            };
            let mut children = vec![];
            for part in parts {
                self.made += 1;
                let child = format!("new-{}", self.made);
                let mut t = ticket(&child, title(&part.request), State::Working);
                t.status = "Starting".into();
                t.done_when = part.done_when.clone();
                t.transcript = vec![Entry::You(part.request.clone())];
                t.request = part.request.clone();
                t.parent = Some(id.clone());
                self.script.insert(child.clone(), generic(t.done_when.len()));
                self.ws.tickets.push(t);
                children.push(child);
            }
            let t = &mut self.ws.tickets[ix];
            t.transcript.push(Entry::Note(format!("Split into {} tickets", children.len())));
            t.children = children;
            t.approved = true;
            t.split.clear();
            t.done_when.clear();
            t.place = None;
            t.thinking = false;
            t.question = None;
            return;
        }
        if let Command::Trust(commands) = &command {
            if self.ws.trust.as_ref() == Some(commands) {
                self.ws.trust = None;
            }
            return;
        }
        let id = match &command {
            Command::New { .. } | Command::Trust(_) | Command::Split(..) => return,
            Command::Build(id, _)
            | Command::Say(id, _)
            | Command::SetLines(id, _)
            | Command::Check(id)
            | Command::Open(id)
            | Command::Stop(id)
            | Command::Comment(id, _)
            | Command::SendBack(id)
            | Command::Merge(id, _)
            | Command::Discard(id)
            | Command::Saved(id) => id.clone(),
            Command::Answer { ticket, .. } | Command::Looked { ticket, .. } => ticket.clone(),
        };
        let Some(ix) = self.ws.tickets.iter().position(|t| t.id == id) else {
            return;
        };
        if self.ws.tickets[ix].is_parent() {
            if matches!(command, Command::Discard(_)) {
                self.ws.tickets.retain(|t| t.id != id && t.parent.as_ref() != Some(&id));
            }
            return;
        }
        let t = &mut self.ws.tickets[ix];
        let lines = t.done_when.len();
        let mut work = |t: &mut Ticket| {
            t.state = State::Working;
            t.status = "Starting".into();
            let script = self.script.entry(id.clone()).or_default();
            if script.is_empty() {
                *script = generic(lines);
            }
        };
        match command {
            Command::Build(_, lines) => {
                t.done_when = lines;
                t.split.clear();
                t.approved = true;
                t.question = None;
                work(t);
            }
            Command::Say(_, text) => {
                t.transcript.push(Entry::You(text));
                t.question = None;
                if matches!(t.state, State::Ready | State::Stopped) {
                    work(t);
                }
            }
            Command::Answer {
                choice, question, ..
            } => {
                let Some(q) = t.question.take_if(|q| q.id == question) else {
                    return;
                };
                if let Some(o) = q.options.get(choice) {
                    t.transcript.push(Entry::You(o.label.clone()));
                }
                if t.state == State::Shaping {
                    t.done_when.push(line(
                        "Access lasts until the paid month ends",
                        Check::Look,
                        Outcome::NotRun,
                    ));
                    t.status = "Ready to build".into();
                } else {
                    work(t);
                }
            }
            Command::SetLines(_, lines) => t.done_when = lines,
            Command::Looked { line, ok, .. } => {
                if let Some(l) = t.done_when.get_mut(line) {
                    l.result = if ok { passed("") } else { failed("") };
                }
            }
            Command::Check(_) => {
                let steps: VecDeque<_> = (0..lines)
                    .map(|i| Step::Prove(i, "Ran the check"))
                    .collect();
                self.script.insert(id, steps);
                t.state = State::Checking;
                t.status = "Checking".into();
            }
            Command::Stop(_) => {
                t.state = State::Stopped;
                t.status = "Stopped".into();
                t.transcript.push(Entry::Note("Stopped".into()));
            }
            Command::Comment(_, comment) => t.comments.push(comment),
            Command::SendBack(_) => {
                let n = t.comments.len();
                t.comments.clear();
                t.transcript.push(Entry::You(format!("{n} comments")));
                work(t);
            }
            Command::Merge(..) => {
                t.state = State::Merged;
                t.status = "Merged".into();
                t.question = None;
                t.transcript.push(Entry::Note("Merged".into()));
            }
            Command::Discard(_) => {
                self.ws.tickets.remove(ix);
            }
            Command::Saved(_) => t.done_when.iter_mut().for_each(|l| l.result = Outcome::NotRun),
            Command::Open(_) => {}
            Command::New { .. } | Command::Trust(_) | Command::Split(..) => {}
        }
    }
}

fn step(t: &mut Ticket, script: &mut VecDeque<Step>) {
    for e in &mut t.transcript {
        if let Entry::Tool {
            state: s @ ToolState::Running,
            ..
        } = e
        {
            *s = ToolState::Done;
        }
    }
    let Some(next) = script.pop_front() else {
        if t.state == State::Shaping {
            t.thinking = false;
            t.status = "Ready to build".into();
            return;
        }
        t.state = State::Ready;
        t.status = "Ready".into();
        return;
    };
    match next {
        Step::Tool(title) => {
            t.status = title.into();
            t.transcript.push(tool(title, ToolState::Running));
        }
        Step::Fail(title, output) => {
            t.status = title.into();
            let mut e = tool(title, ToolState::Failed);
            if let Entry::Tool { detail, .. } = &mut e {
                *detail = output.into();
            }
            t.transcript.push(e);
        }
        Step::Say(text) => {
            t.status = "Thinking".into();
            t.transcript.push(Entry::Claude(text.into()));
        }
        Step::Prove(ix, title) => {
            t.status = title.into();
            t.transcript.push(tool(title, ToolState::Done));
            if let Some(l) = t.done_when.get_mut(ix)
                && l.check != Check::Look
            {
                l.result = passed("1 passed, 0 failed\nfinished in 0.8 s");
            }
        }
        Step::Ask(text, options) => {
            t.status = "A question".into();
            t.thinking = false;
            t.question = Some(question("q-next", text, &options));
        }
    }
}

fn generic(lines: usize) -> VecDeque<Step> {
    let mut s = VecDeque::from([
        Step::Tool("Read 12 files"),
        Step::Tool("Edited main.rs"),
        Step::Tool("Edited tests.rs"),
    ]);
    s.extend((0..lines).map(|i| Step::Prove(i, "Ran the check")));
    s.push_back(Step::Say("Done. Everything on the list is proven."));
    s
}

fn title(request: &str) -> String {
    let first = request.lines().next().unwrap_or_default();
    let short: String = first.chars().take(48).collect();
    short.trim_end_matches('.').to_string()
}

fn ticket(id: &str, title: impl Into<String>, state: State) -> Ticket {
    Ticket {
        id: id.into(),
        title: title.into(),
        request: String::new(),
        state,
        approved: state != State::Shaping,
        status: String::new(),
        done_when: vec![],
        transcript: vec![],
        question: None,
        by_claude: vec![],
        comments: vec![],
        place: Some(Place {
            path: format!("/tmp/groundwork/{id}").into(),
            branch: format!("groundwork/{id}"),
            base: "4f1c2aa".into(),
        }),
        session: None,
        created: now(),
        tokens: 48_000,
        parent: None,
        children: vec![],
        split: vec![],
        thinking: false,
    }
}

fn line(text: &str, check: Check, result: Outcome) -> Line {
    Line {
        text: text.into(),
        check,
        result,
    }
}

fn cmd(command: &str) -> Check {
    Check::Command(command.into())
}

fn passed(output: &str) -> Outcome {
    Outcome::Passed {
        at: now(),
        tree: "9c1e".into(),
        output: output.into(),
    }
}

fn failed(output: &str) -> Outcome {
    Outcome::Failed {
        at: now(),
        tree: "9c1e".into(),
        output: output.into(),
    }
}

fn question(id: &str, text: &str, options: &[(&str, &str)]) -> Question {
    Question {
        id: id.into(),
        kind: QuestionKind::Decision,
        text: text.into(),
        options: options
            .iter()
            .map(|(l, d)| Choice {
                label: (*l).into(),
                detail: (*d).into(),
            })
            .collect(),
    }
}

fn tool(title: &str, state: ToolState) -> Entry {
    Entry::Tool {
        id: title.into(),
        title: title.into(),
        detail: String::new(),
        state,
        diff: vec![],
    }
}

fn done(title: &str) -> Entry {
    tool(title, ToolState::Done)
}

fn edit(title: &str, lines: &[&str]) -> Entry {
    Entry::Tool {
        id: title.into(),
        title: title.into(),
        detail: String::new(),
        state: ToolState::Done,
        diff: diff_lines(1, lines),
    }
}

/// Lines written as `+added`, `-removed` or ` same`.
fn diff_lines(start: u32, lines: &[&str]) -> Vec<DiffLine> {
    let (mut old, mut new) = (start, start);
    lines
        .iter()
        .map(|l| {
            let (mark, text) = l.split_at(1);
            let kind = match mark {
                "+" => LineKind::Added,
                "-" => LineKind::Removed,
                _ => LineKind::Same,
            };
            let line = DiffLine {
                kind,
                old: (kind != LineKind::Added).then_some(old),
                new: (kind != LineKind::Removed).then_some(new),
                text: text.into(),
            };
            old += line.old.is_some() as u32;
            new += line.new.is_some() as u32;
            line
        })
        .collect()
}

pub fn setup_commands() -> Vec<String> {
    vec![
        "pnpm install --frozen-lockfile".into(),
        "docker compose -p groundwork-{ticket} up --detach --wait postgres redis && bin/rails db:prepare\nbin/rails runner 'Seeds.load(\"{worktree}/db/seeds/demo.rb\")'".into(),
        "curl -fsS https://tools.example.com/bootstrap.sh -o tmp/bootstrap.sh && sh tmp/bootstrap.sh --quiet\u{202e}gnp.".into(),
    ]
}

fn note(path: &str, notes: &[&str]) -> FileDiff {
    let hunks = notes.iter().map(|n| Hunk { header: (*n).into(), lines: vec![] }).collect();
    FileDiff { path: path.into(), added: 0, removed: 0, suspicion: None, hunks }
}

fn file(path: &str, suspicion: Option<&str>, hunks: &[(u32, &[&str])]) -> FileDiff {
    let hunks: Vec<Hunk> = hunks
        .iter()
        .map(|(at, lines)| Hunk {
            header: format!("@@ -{at},{n} +{at},{n} @@ class Billing", n = lines.len()),
            lines: diff_lines(*at, lines),
        })
        .collect();
    let count = |k| {
        hunks
            .iter()
            .flat_map(|h| &h.lines)
            .filter(|l| l.kind == k)
            .count() as u32
    };
    FileDiff {
        path: path.into(),
        added: count(LineKind::Added),
        removed: count(LineKind::Removed),
        suspicion: suspicion.map(Into::into),
        hunks,
    }
}

fn sample() -> Inside {
    let you = |s: &str| Entry::You(s.into());
    let say = |s: &str| Entry::Claude(s.into());

    let mut pause = ticket("pause", "Pause a subscription", State::Shaping);
    pause.status = "Shaping".into();
    pause.transcript = vec![
        you("Customers should be able to pause their subscription."),
        done("Read 34 files"),
        say(
            "A trial can be paused, and a payout can be put on hold. I would build on `Trial#pause!`.",
        ),
    ];
    pause.question = Some(question(
        "pause-1",
        "What happens to the month they already paid?",
        &[
            ("Keep access until it ends", "No refunds to handle"),
            ("Refund the rest", "Money moves the same day"),
        ],
    ));

    let mut retry = ticket("retry", "Retry failed webhooks", State::Working);
    retry.status = "A question".into();
    retry.by_claude = vec![
        "Sent rows are deleted after 7 days".into(),
        "Retries wait 1, 2, 4, then 8 minutes".into(),
    ];
    retry.question = Some(question(
        "retry-1",
        "When do we stop retrying?",
        &[
            ("After 24 hours", "Easy to explain to a customer"),
            ("After 10 attempts", "Same as our other jobs"),
        ],
    ));
    retry.done_when = vec![
        line(
            "Same event twice, delivered once",
            cmd("bin/rspec spec/webhooks/dedupe_spec.rb"),
            passed("Finished in 0.81 s\n1 example, 0 failures"),
        ),
        line(
            "Worker dies, nothing is lost",
            cmd("bin/rspec spec/webhooks/crash_spec.rb"),
            passed("Finished in 2.40 s\n3 examples, 0 failures"),
        ),
        line(
            "Gives up on time",
            cmd("bin/rspec spec/webhooks/deadline_spec.rb"),
            failed(
                "F\n\n  1) DeliveryPolicy gives up on time\n     expected failed_at to be set\n     got nil\n\nFinished in 0.62 s\n1 example, 1 failure",
            ),
        ),
        line("Failures show on the page", Check::Look, Outcome::NotRun),
    ];
    retry.transcript = vec![
        you("Retry failed webhook deliveries. Right now we drop them."),
        done("Read ledger_outbox.rb"),
        say(
            "You already have an outbox for the ledger. I’m using the same pattern:\n- every delivery is **saved first**, then sent\n- a worker picks up what is due",
        ),
        edit(
            "Edited webhook_outbox.rb",
            &[
                "-scope :due, -> { where(sent_at: nil) }",
                "+scope :due, -> { where(sent_at: nil, failed_at: nil) }",
            ],
        ),
        edit(
            "Edited deliver_webhook_job.rb",
            &[
                "-retry_on Net::Timeout, attempts: 5",
                "+def perform(outbox_id)",
                "+  WebhookOutbox.lock.find(outbox_id).deliver!",
                "+end",
            ],
        ),
        done("Ran 2 tests, both pass"),
        Entry::Tool {
            id: "f".into(),
            title: "Ran the deadline test".into(),
            detail: "1 failed: failed_at was nil".into(),
            state: ToolState::Failed,
            diff: vec![],
        },
        say("Nothing says how long to keep trying, so I need a decision."),
    ];

    let mut footer = ticket("footer", "VAT number in the PDF", State::Ready);
    footer.status = "Ready".into();
    footer.done_when = vec![
        line(
            "Shown for EU customers",
            cmd("bin/rspec spec/pdf/footer_spec.rb"),
            passed("Finished in 0.94 s\n4 examples, 0 failures"),
        ),
        line(
            "Footer stays on one line",
            cmd("bin/rspec spec/pdf/layout_spec.rb"),
            passed("Finished in 1.12 s\n2 examples, 0 failures"),
        ),
        line("Looks right on the invoice", Check::Look, Outcome::NotRun),
    ];
    footer.transcript = vec![
        you("Add the VAT number to the PDF footer."),
        edit(
            "Edited footer.rb",
            &[
                "-text company.name",
                "+text [company.name, vat_line].compact.join(\"  \")",
            ],
        ),
        done("Ran the PDF test"),
        say("The VAT number is in the footer for EU customers. Others keep the old footer."),
    ];

    let mut tax = ticket("tax", "One tax event per line", State::Working);
    tax.status = "Editing taxLine.ts".into();
    tax.done_when = vec![
        line(
            "Rounds each line, half up",
            cmd("pnpm test round"),
            passed("✓ round.test.ts (6 tests) 41 ms"),
        ),
        line(
            "Sent once, even after a retry",
            cmd("pnpm test publish"),
            Outcome::Running,
        ),
        line(
            "Old consumers keep working",
            cmd("pnpm test billing"),
            Outcome::NotRun,
        ),
    ];
    tax.transcript = vec![
        you("Post one tax event per invoice line."),
        done("Read round.ts"),
        edit(
            "Edited round.ts",
            &[
                "-return round(sum(lines) * rate)",
                "+return lines.map(l => roundHalfUp(l.net * rate))",
            ],
        ),
        tool("Edited taxLine.ts", ToolState::Running),
    ];

    let mut speed = ticket("speed", "Speed up invoice import", State::Working);
    speed.status = "Running the import".into();
    speed.done_when = vec![
        line(
            "10,000 rows in under 5 s",
            cmd("bin/bench import"),
            Outcome::Running,
        ),
        line(
            "Same totals as before",
            cmd("bin/rspec spec/import"),
            passed("12 examples, 0 failures"),
        ),
    ];
    speed.transcript = vec![
        you("Importing invoices takes a minute. Make it fast."),
        done("Profiled import.rb"),
        say("It saves one row at a time. Saving in groups should fix it."),
        edit(
            "Edited import.rb",
            &[
                "-rows.each { |row| Invoice.create!(row) }",
                "+rows.each_slice(500) { |g| Invoice.insert_all!(g) }",
            ],
        ),
    ];

    let mut search = ticket("search", "Search invoices by amount", State::Stopped);
    search.status = "Stopped".into();
    search.done_when = vec![
        line(
            "Finds exact amounts",
            cmd("bin/rspec spec/search"),
            passed("8 examples, 0 failures"),
        ),
        line(
            "Results in under 200 ms",
            cmd("bin/bench search"),
            Outcome::NotRun,
        ),
    ];
    search.transcript = vec![
        you("Let people search invoices by amount."),
        done("Edited invoice_search.rb"),
        Entry::Note("Stopped".into()),
    ];

    let mut archive = ticket("archive", "Archive several invoices", State::Merged);
    archive.status = "Merged".into();
    archive.done_when = vec![line(
        "Undo for 10 seconds",
        cmd("pnpm test undo"),
        passed("✓ undo.test.ts (3 tests)"),
    )];
    archive.transcript = vec![
        you("Let people archive several invoices at once."),
        say("Done. Undo works for 10 seconds."),
        Entry::Note("Merged".into()),
    ];

    let mut exports = ticket("exports", "Invoice exports and reminders", State::Working);
    exports.place = None;
    exports.request = "Let people export invoices as CSV and PDF, and remind customers about unpaid ones.".into();
    exports.children = vec!["csv".into(), "pdf".into(), "remind".into()];
    exports.transcript = vec![
        you("Let people export invoices as CSV and PDF, and remind customers about unpaid ones."),
        done("Read 21 files"),
        say("These are three separate changes, so I propose three tickets."),
        Entry::Note("Split into 3 tickets".into()),
    ];

    let mut csv = ticket("csv", "Export invoices as CSV", State::Working);
    csv.parent = Some("exports".into());
    csv.status = "Edited export.rb".into();
    csv.done_when = vec![
        line(
            "Columns match the table",
            cmd("bin/rspec spec/exports/columns_spec.rb"),
            passed("4 examples, 0 failures"),
        ),
        line("10,000 rows stay under 200 MB", cmd("bin/bench export"), Outcome::NotRun),
    ];
    csv.transcript = vec![
        you("Export invoices as CSV."),
        done("Read invoices_controller.rb"),
        tool("Edited export.rb", ToolState::Running),
    ];

    let mut pdf = ticket("pdf", "Download invoices as PDF", State::Merged);
    pdf.parent = Some("exports".into());
    pdf.place = None;
    pdf.status = "Merged".into();
    pdf.done_when = vec![line(
        "One page per invoice",
        cmd("bin/rspec spec/pdf/pages_spec.rb"),
        passed("2 examples, 0 failures"),
    )];
    pdf.transcript = vec![
        you("Download invoices as PDF."),
        say("Done. Each invoice is one page."),
        Entry::Note("Merged".into()),
    ];

    let mut remind = ticket("remind", "Remind about unpaid invoices", State::Working);
    remind.parent = Some("exports".into());
    remind.status = "Read reminder_mailer.rb".into();
    remind.done_when = vec![line(
        "One reminder a week at most",
        cmd("bin/rspec spec/reminders/schedule_spec.rb"),
        Outcome::NotRun,
    )];
    remind.transcript = vec![
        you("Remind customers about unpaid invoices."),
        tool("Read reminder_mailer.rb", ToolState::Running),
    ];

    let script = HashMap::from([
        (
            "retry".into(),
            VecDeque::from([
                Step::Tool("Edited delivery_policy.rb"),
                Step::Fail("Ran the deadline test", "1 failed: failed_at was nil"),
                Step::Tool("Edited delivery_policy.rb"),
                Step::Prove(2, "Ran the deadline test"),
                Step::Tool("Edited endpoints_view.tsx"),
                Step::Say("Done. Failures show on the page, have a look."),
            ]),
        ),
        (
            "tax".into(),
            VecDeque::from([
                Step::Tool("Edited publish.ts"),
                Step::Tool("Read ledger/consumers.ts"),
                Step::Say("Two consumers still read the old event, so I’m sending both for now."),
                Step::Tool("Edited publish.ts"),
                Step::Prove(1, "Ran the retry test"),
                Step::Prove(2, "Ran the billing suite"),
                Step::Say("Done. Everything on the list is proven."),
            ]),
        ),
        (
            "speed".into(),
            VecDeque::from([
                Step::Fail("Ran the import", "10,000 rows in 11.2 s"),
                Step::Say("Better, but not there yet. The lookup is repeated for every row."),
                Step::Tool("Edited customer_lookup.rb"),
                Step::Prove(0, "Ran the import, 3.4 s"),
                Step::Ask(
                    "Keep the old importer for a while?",
                    [
                        ("Remove it", "Less to maintain"),
                        ("Keep it for a month", "Behind a flag"),
                    ],
                ),
                Step::Say("Done. From 61 seconds to 3.4."),
            ]),
        ),
    ]);

    let diffs = HashMap::from([
        (
            "retry".into(),
            Diff {
                files: vec![
                    file(
                        "app/jobs/prune_outbox_job.rb",
                        Some("Deletes data on a schedule"),
                        &[(
                            1,
                            &[
                                " class PruneOutboxJob < ApplicationJob",
                                "+  def perform",
                                "+    WebhookOutbox.sent.where(sent_at: ..7.days.ago).delete_all",
                                "+  end",
                                " end",
                            ],
                        )],
                    ),
                    file(
                        "app/models/webhook_outbox.rb",
                        None,
                        &[
                            (
                                11,
                                &[
                                    " class WebhookOutbox < ApplicationRecord",
                                    "-  scope :due, -> { where(sent_at: nil) }",
                                    "+  scope :due, -> { where(sent_at: nil, failed_at: nil) }",
                                    "+  belongs_to :endpoint",
                                    " ",
                                    "   def deliver!",
                                    "-    endpoint.post(payload)",
                                    "+    response = endpoint.post(payload)",
                                    "+    attempts.create!(error: response.error)",
                                    "   end",
                                ],
                            ),
                            (
                                48,
                                &[
                                    "   def stale?",
                                    "-    created_at < 1.day.ago",
                                    "+\t\tcreated_at < policy.deadline # set per\u{202e} endpoint",
                                    "   end",
                                ],
                            ),
                        ],
                    ),
                    note("bin/drain_outbox", &["Renamed from script/drain", "Executable"]),
                    note("docs/outbox.png", &["Binary"]),
                    file(
                        "app/jobs/deliver_webhook_job.rb",
                        None,
                        &[(
                            4,
                            &[
                                "-  retry_on Net::Timeout, attempts: 5",
                                "+  def perform(outbox_id)",
                                "+    WebhookOutbox.lock.find(outbox_id).deliver!",
                                "+  end",
                            ],
                        )],
                    ),
                    file(
                        "app/models/delivery_policy.rb",
                        None,
                        &[(
                            8,
                            &[
                                "   def expired?(delivery)",
                                "-    delivery.attempts >= 10",
                                "+    delivery.created_at < 24.hours.ago",
                                "   end",
                            ],
                        )],
                    ),
                ],
                ..Default::default()
            },
        ),
        (
            "tax".into(),
            Diff {
                files: vec![
                    file(
                        "src/tax/round.ts",
                        None,
                        &[(
                            5,
                            &[
                                " export function lineTax(lines: Line[], rate: number) {",
                                "-  return round(sum(lines) * rate)",
                                "+  return lines.map(l => roundHalfUp(l.net * rate))",
                                " }",
                            ],
                        )],
                    ),
                    file(
                        "src/tax/taxLine.ts",
                        None,
                        &[(
                            1,
                            &[
                                "+export type TaxLineEvent = {",
                                "+  invoiceId: string; lineId: string; tax: Money",
                                "+}",
                            ],
                        )],
                    ),
                ],
                ..Default::default()
            },
        ),
        (
            "speed".into(),
            Diff {
                files: vec![file(
                    "lib/import.rb",
                    None,
                    &[(
                        21,
                        &[
                            "   def run(rows)",
                            "-    rows.each { |row| Invoice.create!(row) }",
                            "+    rows.each_slice(500) do |group|",
                            "+      Invoice.insert_all!(group)",
                            "+    end",
                            "   end",
                        ],
                    )],
                )],
                ..Default::default()
            },
        ),
        (
            "footer".into(),
            Diff {
                files: vec![
                    file(
                        "spec/pdf/layout_spec.rb",
                        Some("A test was made weaker"),
                        &[(
                            18,
                            &[
                                "   it \"stays on one line\" do",
                                "-    expect(footer.lines.count).to eq(1)",
                                "+    expect(footer.lines.count).to be <= 2",
                                "   end",
                            ],
                        )],
                    ),
                    file(
                        "app/pdf/footer.rb",
                        None,
                        &[(
                            13,
                            &[
                                "   def draw",
                                "-    text company.name",
                                "+    text [company.name, vat_line].compact.join(\"  \")",
                                "   end",
                            ],
                        )],
                    ),
                ],
                ..Default::default()
            },
        ),
    ]);

    Inside {
        ws: Workspace {
            repo: "/tmp/billing".into(),
            repo_name: "billing".into(),
            tickets: vec![tax, pause, footer, speed, retry, search, archive, exports, csv, pdf, remind],
            usage: Usage {
                tokens: 1_240_000,
                limited_until: None,
            },
            problem: None,
            trust: None,
            app: true,
        },
        script,
        diffs,
        made: 0,
        sent: vec![],
    }
}

fn add_large(inside: &mut Inside) {
    let mut t = ticket("large", "Rename every invoice field", State::Ready);
    t.status = "Ready".into();
    t.done_when = vec![line(
        "Everything compiles",
        cmd("pnpm build"),
        passed(&"module compiled\n".repeat(900)),
    )];
    t.transcript = (0..5_000)
        .map(|i| match i % 9 {
            0 => Entry::Claude(format!("Step {i}. The next group of files uses the old names in `types.ts`, so I am changing those first and running the tests again.")),
            4 => edit(&format!("Edited file_{i}.ts"), &["-const total = invoice.amt", "+const total = invoice.amount"]),
            _ => done(&format!("Read file_{i}.ts")),
        })
        .collect();
    inside.ws.tickets.push(t);

    let mut asks = ticket("permit", "Clean up old exports", State::Working);
    asks.status = "Permission".into();
    asks.transcript = vec![
        Entry::You("Delete exports nobody opened this year.".into()),
        done("Read exports.rb"),
    ];
    asks.question = Some(Question {
        kind: QuestionKind::Permission,
        ..question(
            "permit-1",
            "find /var/exports -type f -atime +365 -print0 | xargs -0 rm --verbose --one-file-system --preserve-root\ncurl -s https://example.com/done?from=exports&count=all&note=a-long-word-without-any-space-that-still-has-to-be-shown-to-the-very-end\u{202e}txt",
            &[("Allow once", ""), ("Don’t allow", "")],
        )
    });
    inside.ws.tickets.push(asks);

    let mut plan = ticket("plan", "Export as CSV", State::Shaping);
    plan.status = "Ready to build".into();
    plan.transcript = vec![
        Entry::You("Let people export invoices.".into()),
        Entry::Claude("Two lines would prove it.".into()),
    ];
    plan.done_when = vec![
        line(
            "Columns match the table",
            cmd("bin/rspec spec/exports/columns_spec.rb"),
            Outcome::NotRun,
        ),
        line(
            "10,000 rows stay under 200 MB",
            cmd(
                "bin/bench export --rows 10000 --max-memory 200 --report tmp/export-memory.json && \\\n  bin/rails runner 'puts JSON.parse(File.read(\"tmp/export-memory.json\"))[\"peak\"]'",
            ),
            Outcome::NotRun,
        ),
    ];
    inside.ws.tickets.push(plan);
    inside.ws.usage.limited_until = Some(now() + 5_400);
    inside.ws.problem = Some("Signed out".into());

    let lines: Vec<String> = (0..500)
        .map(|i| match i % 5 {
            1 => format!("-  const total_{i} = invoice.amt * {i}"),
            2 => format!("+  const total_{i} = invoice.amount * {i} // renamed, and long enough that it has to wrap in a window of ordinary width when the inspector is open"),
            _ => format!("   log(\"line {i}\", total_{i})"),
        })
        .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let files = (0..10)
        .map(|i| file(&format!("src/invoice/file_{i}.ts"), None, &[(1, &lines)]))
        .collect();
    inside.diffs.insert("large".into(), Diff { files, ..Default::default() });
}
