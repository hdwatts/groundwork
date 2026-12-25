//! Tickets on disk: `<root>/tickets/<id>.json`, each replaced in one step.

use crate::model::{Ticket, TicketId};
use anyhow::{Context, Result, bail};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub struct Store {
    tickets: PathBuf,
}

impl Store {
    pub fn open(root: PathBuf) -> Result<Store> {
        let tickets = root.join("tickets");
        fs::create_dir_all(&tickets).with_context(|| format!("Could not create {}", tickets.display()))?;
        Ok(Store { tickets })
    }

    /// Oldest first. Files that cannot be read are reported on stderr and left where they are.
    pub fn load(&self) -> Result<Vec<Ticket>> {
        let entries = fs::read_dir(&self.tickets)
            .with_context(|| format!("Could not read {}", self.tickets.display()))?;
        let mut tickets = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            match read(&path) {
                Ok(ticket) => tickets.push(ticket),
                Err(e) => eprintln!("groundwork: skipped {}: {e:#}", path.display()),
            }
        }
        tickets.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
        Ok(tickets)
    }

    pub fn save(&self, t: &Ticket) -> Result<()> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = self.path(&t.id)?;
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = self.tickets.join(format!(".{}.{}.{n}.tmp", t.id, std::process::id()));
        let write = || -> Result<()> {
            let mut file = File::create(&temp)?;
            file.write_all(&serde_json::to_vec_pretty(t)?)?;
            // Without this a power cut can leave the new name pointing at an empty file.
            file.sync_all()?;
            fs::rename(&temp, &path)?;
            Ok(())
        };
        write()
            .inspect_err(|_| {
                let _ = fs::remove_file(&temp);
            })
            .with_context(|| format!("Could not save {}", path.display()))
    }

    pub fn remove(&self, id: &TicketId) -> Result<()> {
        let path = self.path(id)?;
        match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(e).with_context(|| format!("Could not remove {}", path.display()))
            }
            _ => Ok(()),
        }
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        if id.is_empty() || id.starts_with('.') || id.contains(['/', '\0']) {
            bail!("Not a ticket id: {id:?}");
        }
        Ok(self.tickets.join(format!("{id}.json")))
    }
}

fn read(path: &Path) -> Result<Ticket> {
    let ticket: Ticket = serde_json::from_slice(&fs::read(path)?)?;
    // A copy such as "a 2.json" would otherwise show up as a second ticket with the same id.
    if path.file_stem().is_none_or(|s| s != ticket.id.as_str()) {
        bail!("the file belongs to ticket {:?}", ticket.id);
    }
    Ok(ticket)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::testing::Temp;
    use crate::model::State;

    fn ticket(id: &str, created: u64) -> Ticket {
        Ticket {
            id: id.into(),
            title: "Título".into(),
            request: "do it".into(),
            state: State::Ready,
            approved: true,
            status: String::new(),
            done_when: vec![],
            transcript: vec![],
            question: None,
            by_claude: vec![],
            comments: vec![],
            place: None,
            session: None,
            created,
            tokens: 7,
            parent: None,
            children: vec![],
            split: vec![],
            thinking: false,
        }
    }

    #[test]
    fn saves_replaces_orders_and_removes() {
        let temp = Temp::new();
        let store = Store::open(temp.path.join("a/b")).unwrap();
        store.save(&ticket("late", 9)).unwrap();
        store.save(&ticket("early", 1)).unwrap();
        let mut changed = ticket("late", 9);
        changed.title = "New".into();
        store.save(&changed).unwrap();
        let store = Store::open(temp.path.join("a/b")).unwrap();
        let all = store.load().unwrap();
        assert_eq!(all.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["early", "late"]);
        assert_eq!((all[0].title.as_str(), all[1].title.as_str()), ("Título", "New"));
        store.remove(&"late".into()).unwrap();
        store.remove(&"late".into()).unwrap();
        assert_eq!(store.load().unwrap().len(), 1);
        assert_eq!(fs::read_dir(&store.tickets).unwrap().count(), 1, "no temp files stay");
    }

    #[test]
    fn unreadable_files_are_skipped_and_kept() {
        let temp = Temp::new();
        let store = Store::open(temp.path.clone()).unwrap();
        store.save(&ticket("good", 1)).unwrap();
        fs::write(store.tickets.join("bad.json"), "{\"id\":").unwrap();
        fs::copy(store.tickets.join("good.json"), store.tickets.join("good 2.json")).unwrap();
        assert_eq!(store.load().unwrap().len(), 1);
        assert!(store.tickets.join("bad.json").exists());
        assert!(store.tickets.join("good 2.json").exists());
    }

    #[test]
    fn ids_cannot_leave_the_folder() {
        let temp = Temp::new();
        let store = Store::open(temp.path.join("root")).unwrap();
        fs::write(temp.path.join("x.json"), "mine").unwrap();
        for id in ["../../x", "", ".x", "a/b"] {
            assert!(store.save(&ticket(id, 1)).is_err(), "{id}");
            assert!(store.remove(&id.to_string()).is_err(), "{id}");
        }
        assert_eq!(fs::read_to_string(temp.path.join("x.json")).unwrap(), "mine");
    }
}
