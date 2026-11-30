//! A deliberately narrow disk format. User-authored titles can be derived from
//! prompts, so even the title is reconstructed from trusted display data on load.
use super::{Session, SessionId, SessionIds, SessionStore, State};
use crate::fixtures::SAMPLES;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_FILE: usize = 2 * 1024 * 1024;
const MAX_TIMESTAMP: u64 = 253402300799; // Last second of year 9999.

#[derive(Serialize, Deserialize)]
struct Catalog {
    version: u8,
    last_id: u64,
    active: Option<u64>,
    sessions: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: u64,
    pinned: bool,
    created: u64,
    active_at: u64,
    fixture: Option<String>,
    failed: bool,
    turns: u64,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid session catalog")
}

impl Catalog {
    fn from_store(store: &SessionStore) -> Self {
        let timestamp = |t: SystemTime| t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        Self {
            version: 1,
            last_id: store.last_id(),
            active: store.active_id().map(SessionId::get),
            sessions: store
                .all()
                .iter()
                .map(|s| Row {
                    id: s.id.get(),
                    pinned: s.pinned,
                    created: timestamp(s.created_at),
                    active_at: timestamp(s.last_activity),
                    fixture: s.snapshot.map(|f| f.resource_id.to_owned()),
                    failed: s.state == State::Failed,
                    turns: s.turn_count,
                })
                .collect(),
        }
    }

    fn into_store(self) -> io::Result<SessionStore> {
        if self.version != 1 || self.last_id > i64::MAX as u64 {
            return Err(invalid());
        }
        let mut seen = HashSet::new();
        let mut sessions = Vec::with_capacity(self.sessions.len());
        for row in self.sessions {
            if row.id == 0
                || row.id > self.last_id
                || !seen.insert(row.id)
                || row.turns > i64::MAX as u64
                || row.created > MAX_TIMESTAMP
                || row.active_at > MAX_TIMESTAMP
            {
                return Err(invalid());
            }
            let snapshot = row
                .fixture
                .as_ref()
                .map(|id| {
                    SAMPLES
                        .iter()
                        .find(|s| s.resource_id == id)
                        .ok_or_else(invalid)
                })
                .transpose()?;
            let title = snapshot
                .map(|s| s.title.to_owned())
                .unwrap_or_else(|| format!("Session {}", row.id));
            let mut session = Session::empty(SessionId(row.id), title);
            session.pinned = row.pinned;
            session.created_at = UNIX_EPOCH + Duration::from_secs(row.created);
            session.last_activity = UNIX_EPOCH + Duration::from_secs(row.active_at);
            session.snapshot = snapshot;
            // Only the recorded opening is recoverable after a restart.
            session.show_opening = snapshot.is_some();
            session.turn_count = row.turns;
            session.state = match (snapshot, row.failed) {
                (None, _) => State::Empty,
                (Some(_), true) => State::Failed,
                (Some(_), false) => State::Ready,
            };
            sessions.push(session);
        }
        let mut store = SessionStore::new(sessions, SessionIds(self.last_id));
        if let Some(id) = self.active {
            let index = store.index_of(SessionId(id)).ok_or_else(invalid)?;
            store.set_active(index);
        }
        Ok(store)
    }

    fn load(path: &Path) -> io::Result<Option<SessionStore>> {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut bytes = Vec::new();
        file.take((MAX_FILE + 1) as u64).read_to_end(&mut bytes)?;
        if bytes.len() > MAX_FILE {
            return Err(invalid());
        }
        serde_json::from_slice::<Self>(&bytes)?
            .into_store()
            .map(Some)
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(invalid)?)?;
        serde_json::to_writer(&mut file, self)?;
        if file.as_file().metadata()?.len() > MAX_FILE as u64 {
            return Err(invalid());
        }
        file.flush()?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}

/// One writer per preferences directory. A second app can still use an ephemeral workspace.
pub struct MetadataWriter {
    sender: Option<mpsc::Sender<Catalog>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl MetadataWriter {
    pub fn open(path: PathBuf) -> io::Result<(Self, Option<SessionStore>)> {
        fs::create_dir_all(path.parent().ok_or_else(invalid)?)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))?;
        lock.try_lock()?;
        let store = Catalog::load(&path)?;
        let (sender, receiver) = mpsc::channel::<Catalog>();
        let worker = thread::Builder::new()
            .name("session-metadata".into())
            .spawn(move || {
                let _lock = lock;
                while let Ok(mut catalog) = receiver.recv() {
                    for newer in receiver.try_iter() {
                        catalog = newer;
                    }
                    if catalog.save(&path).is_err() {
                        eprintln!("Klyro could not save session metadata.");
                    }
                }
            })?;
        Ok((
            Self {
                sender: Some(sender),
                worker: Some(worker),
            },
            store,
        ))
    }

    pub fn checkpoint(&self, store: &SessionStore) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(Catalog::from_store(store));
        }
    }
}

impl Drop for MetadataWriter {
    fn drop(&mut self) {
        drop(self.sender.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_safe_fields_and_never_writes_user_content() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sessions.json");
        let (writer, previous) = MetadataWriter::open(path.clone()).unwrap();
        assert!(previous.is_none());
        assert!(MetadataWriter::open(path.clone()).is_err());
        let mut ids = SessionIds::default();
        let mut store = SessionStore::new(crate::fixtures::sessions(&mut ids), ids);
        let (id, index) = store.create("token=never-on-disk".into());
        store.toggle_pin(id);
        store.set_active(index);
        writer.checkpoint(&store);
        drop(writer);
        assert!(!fs::read_to_string(&path).unwrap().contains("never-on-disk"));
        let (writer, previous) = MetadataWriter::open(path.clone()).unwrap();
        let mut restored = previous.unwrap();
        assert_eq!(restored.active_id(), Some(id));
        assert!(restored.active().unwrap().pinned);
        assert_eq!(
            restored.all()[0].snapshot.unwrap().resource_id,
            SAMPLES[0].resource_id
        );
        assert!(restored.all()[1].state == State::Failed);
        for row in store.all() {
            restored.remove(row.id);
        }
        writer.checkpoint(&restored);
        drop(writer);
        let mut empty = Catalog::load(&path).unwrap().unwrap();
        assert!(empty.is_empty());
        assert!(empty.create("new".into()).0 > id);
    }

    #[test]
    fn preserves_an_unreadable_or_newer_catalog() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sessions.json");
        for data in [
            "broken",
            r#"{"version":2,"last_id":0,"active":null,"sessions":[]}"#,
        ] {
            fs::write(&path, data).unwrap();
            assert!(MetadataWriter::open(path.clone()).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), data);
        }
    }
}
