//! Runs one shell command to its end, or until it is timed out or cancelled.
//! Or, for the app, lets it run as long as it likes.

use anyhow::{Context, Result};
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const KEEP_CHARS: usize = 20_000;
/// A character is at most four bytes, so this always holds the last `KEEP_CHARS`.
const KEEP_BYTES: usize = KEEP_CHARS * 4 + 4;

#[derive(Clone, Debug)]
pub struct Ran {
    pub ok: bool,
    /// Last 20,000 characters, stdout and stderr in the order they were written.
    pub output: String,
    pub timed_out: bool,
}

unsafe extern "C" {
    safe fn kill(pid: i32, signal: i32) -> i32;
}
const SIGKILL: i32 = 9;
const SIGSTOP: i32 = 17;

pub fn run(
    command: &str,
    cwd: &Path,
    env: &[(String, String)],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<Ran> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(Ran { ok: false, output: String::new(), timed_out: false });
    }
    let (mut child, output, finished) = start(command, cwd, env)?;
    let group = child.id() as i32;

    let started = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(e) => {
                end(group);
                return Err(e.into());
            }
        }
        timed_out = started.elapsed() >= timeout;
        if timed_out || cancel.load(Ordering::Relaxed) {
            break None;
        }
        thread::sleep(Duration::from_millis(15));
    };
    // Also after a normal end: nothing a check left in the background may outlive it.
    end(group);
    child.wait()?;
    // Bounded, because a process that left the group can hold the pipe open for ever.
    let _ = finished.recv_timeout(Duration::from_secs(2));
    Ok(Ran { ok: status.is_some_and(|s| s.success()), output: tail(&output), timed_out })
}

/// Waits for the command to end, however long that is, and leaves whatever it started in the
/// background running. For the app, which the person closes themselves.
pub fn launch(command: &str, cwd: &Path, env: &[(String, String)]) -> Result<Ran> {
    let (mut child, output, finished) = start(command, cwd, env)?;
    let status = child.wait()?;
    let _ = finished.recv_timeout(Duration::from_secs(2));
    Ok(Ran { ok: status.success(), output: tail(&output), timed_out: false })
}

type Output = Arc<Mutex<Vec<u8>>>;

/// Starts the command in its own process group, keeping the end of what it writes.
/// The receiver hears when nothing can write any more.
fn start(command: &str, cwd: &Path, env: &[(String, String)]) -> Result<(Child, Output, mpsc::Receiver<()>)> {
    let (mut reader, writer) = std::io::pipe()?;
    let child = Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .current_dir(cwd)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer)
        .process_group(0)
        .spawn()
        .with_context(|| format!("Could not run {command:?} in {}", cwd.display()))?;
    // The Command, dropped above, held our copies of the writing end. The pipe now ends with the group.

    let output = Arc::new(Mutex::new(Vec::new()));
    let (done, finished) = mpsc::channel();
    let collected = output.clone();
    thread::spawn(move || {
        let mut chunk = [0; 64 * 1024];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let mut kept = collected.lock().unwrap_or_else(PoisonError::into_inner);
                    kept.extend_from_slice(&chunk[..n]);
                    if kept.len() > KEEP_BYTES * 2 {
                        let extra = kept.len() - KEEP_BYTES;
                        kept.drain(..extra);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = done.send(());
    });
    Ok((child, output, finished))
}

/// The last `KEEP_CHARS` of what was written.
fn tail(output: &Output) -> String {
    let bytes = output.lock().unwrap_or_else(PoisonError::into_inner);
    let text = String::from_utf8_lossy(&bytes);
    let skip = text.chars().count().saturating_sub(KEEP_CHARS);
    text.chars().skip(skip).collect()
}

/// Kills a whole process group. Its processes die one after the other, and a shell whose child
/// died first would go on with its next command, so all of them are stopped before.
fn end(group: i32) {
    kill(-group, SIGSTOP);
    kill(-group, SIGKILL);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::testing::Temp;
    use std::fs;

    const LONG: Duration = Duration::from_secs(30);

    fn go(command: &str, cwd: &Path, timeout: Duration) -> Ran {
        run(command, cwd, &[("WORD".into(), "a b".into())], timeout, &AtomicBool::new(false)).unwrap()
    }

    /// Reads a pid written by the command and waits for that process to be gone.
    fn assert_dies(file: &Path) {
        let pid: i32 = fs::read_to_string(file).unwrap().trim().parse().unwrap();
        for _ in 0..100 {
            if kill(pid, 0) != 0 {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        kill(pid, SIGKILL);
        panic!("{pid} is still alive");
    }

    #[test]
    fn reports_result_output_folder_and_environment() {
        let temp = Temp::new();
        fs::write(temp.path.join("here"), "").unwrap();
        let ran = go("ls; echo \"$WORD\" >&2; echo end", &temp.path, LONG);
        assert!(ran.ok && !ran.timed_out);
        assert_eq!(ran.output, "here\na b\nend\n");
        let ran = go("echo no; exit 3", &temp.path, LONG);
        assert!(!ran.ok && !ran.timed_out);
        assert_eq!(ran.output, "no\n");
        assert!(!go("kill -9 $$", &temp.path, LONG).ok);
        assert!(run("true", &temp.path.join("gone"), &[], LONG, &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn large_output_keeps_the_end() {
        let temp = Temp::new();
        let command = "yes 'é€😀' | head -n 1000000; yes err | head -n 300000 >&2; yes 'é€😀' | head -n 6000; printf last";
        let ran = go(command, &temp.path, LONG);
        assert!(ran.ok);
        assert_eq!(ran.output.chars().count(), KEEP_CHARS);
        assert!(ran.output.ends_with("é€😀\nlast"));
        assert!(!ran.output.contains('\u{fffd}'));
    }

    #[test]
    fn timeout_kills_grandchildren() {
        let temp = Temp::new();
        let started = Instant::now();
        let command = "echo before; sh -c 'sleep 60 & echo $! > pid; wait'; echo after";
        let ran = go(command, &temp.path, Duration::from_secs(3));
        assert!(ran.timed_out && !ran.ok);
        // The shell may add that its child was killed.
        assert!(ran.output.starts_with("before\n") && !ran.output.contains("after"), "{}", ran.output);
        assert!(started.elapsed() < Duration::from_secs(20));
        assert_dies(&temp.path.join("pid"));
    }

    #[test]
    fn cancel_kills_grandchildren() {
        let temp = Temp::new();
        let cancel = AtomicBool::new(false);
        let pid = temp.path.join("pid");
        let command = "sh -c 'sleep 60 & echo $! > pid; wait'";
        thread::scope(|s| {
            let running = s.spawn(|| run(command, &temp.path, &[], LONG, &cancel).unwrap());
            while fs::read_to_string(&pid).unwrap_or_default().trim().is_empty() {
                thread::sleep(Duration::from_millis(10));
            }
            cancel.store(true, Ordering::Relaxed);
            let ran = running.join().unwrap();
            assert!(!ran.ok && !ran.timed_out);
        });
        assert_dies(&pid);
        fs::remove_file(&pid).unwrap();
        run("echo 1 > pid", &temp.path, &[], LONG, &cancel).unwrap();
        assert!(!pid.exists(), "nothing starts once cancelled");
    }

    #[test]
    fn background_processes_do_not_outlive_the_check() {
        let temp = Temp::new();
        let started = Instant::now();
        let ran = go("sleep 60 & echo $! > pid; echo ok", &temp.path, LONG);
        assert!(ran.ok);
        assert_eq!(ran.output, "ok\n");
        assert!(started.elapsed() < Duration::from_secs(20));
        assert_dies(&temp.path.join("pid"));
    }

    #[test]
    fn nothing_runs_after_the_command_that_was_stopped() {
        let temp = Temp::new();
        thread::scope(|s| {
            for i in 0..24 {
                let path = &temp.path;
                s.spawn(move || {
                    let command = format!("sh -c 'sleep 60 & wait'; touch after{i}");
                    assert!(go(&command, path, Duration::from_millis(400)).timed_out);
                });
            }
        });
        thread::sleep(Duration::from_millis(200));
        assert_eq!(fs::read_dir(&temp.path).unwrap().count(), 0);
    }
}
