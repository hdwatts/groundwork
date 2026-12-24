mod app;
mod demo;

use groundwork_core::engine::{Config, Engine};
use groundwork_core::{bridge, git};
use std::path::{Path, PathBuf};
use std::time::Duration;

const USAGE: &str = "usage: groundwork [--repo <folder>] [--profile <name>] [--model <name>]
       groundwork --demo [--large] [--still]";

fn main() {
    // Claude Code starts this same program as its hook and as its MCP server.
    if let Some(code) = bridge::helper(std::env::args_os().skip(1)) {
        std::process::exit(code);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    if has("--help") {
        println!("{USAGE}");
        return;
    }
    // `--large` adds a 5,000 entry transcript and a 5,000 line diff. `--still` stops the agents.
    if has("--demo") {
        let (out, snapshots) = async_channel::unbounded();
        let demo = demo::Demo::new(out, has("--large"));
        if !has("--still") {
            demo.run(Duration::from_millis(2_600));
        }
        return app::run(demo, snapshots);
    }
    if let Err(e) = open(value("--repo"), value("--profile"), value("--model")) {
        eprintln!("groundwork: {e:#}\n{USAGE}");
        std::process::exit(1);
    }
}

fn open(repo: Option<String>, profile: Option<String>, model: Option<String>) -> anyhow::Result<()> {
    let repo = git::root(Path::new(repo.as_deref().unwrap_or(".")))?;
    let profile = profile.unwrap_or_else(|| "main".into());
    anyhow::ensure!(
        !profile.is_empty() && profile.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "a profile name has only letters, digits and dashes"
    );
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    // Not in Application Support: many build tools fail on a path with a space, and worktrees live here.
    let data = home.join(".groundwork").join(&profile).join(folder(&repo));
    let (engine, from_engine) = Engine::start(Config {
        repo,
        data,
        profile,
        app: std::env::current_exe()?,
        // For trying the whole app without Claude: point this at `fake-claude`.
        claude: std::env::var_os("GROUNDWORK_CLAUDE").map(PathBuf::from),
        model,
    })?;
    let (out, snapshots) = async_channel::unbounded();
    std::thread::spawn(move || {
        for workspace in from_engine {
            if out.send_blocking(workspace).is_err() {
                break;
            }
        }
    });
    app::run(engine, snapshots);
    Ok(())
}

/// The repo's name, and enough of its path to keep two repos with one name apart.
fn folder(repo: &Path) -> String {
    let hash = repo.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let name: String = repo
        .file_name()
        .map(|n| n.to_string_lossy().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(24).collect())
        .unwrap_or_default();
    format!("{name}-{:06x}", hash & 0xff_ffff)
}
