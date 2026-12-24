mod app;
mod demo;

use std::time::Duration;

fn main() {
    let has = |flag: &str| std::env::args().any(|a| a == flag);
    // `--large` adds a 5,000 entry transcript and a 5,000 line diff. `--still` stops the agents.
    if has("--demo") {
        let (out, snapshots) = async_channel::unbounded();
        let demo = demo::Demo::new(out, has("--large"));
        if !has("--still") {
            demo.run(Duration::from_millis(2_600));
        }
        return app::run(demo, snapshots);
    }
    eprintln!("usage: groundwork --demo [--large] [--still]");
    std::process::exit(2);
}
