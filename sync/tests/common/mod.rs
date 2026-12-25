//! Một máy trong bộ nhớ: `Ledger` thật, hộp gửi và kho ảnh giả. Dùng chung cho test với server giả và server thật.

use blitz_core::ledger::{Change, Ledger, Stamp, Stored, Write};
use blitz_core::model::{Id, Task};
use blitz_core::wire::{Oops, SyncState};
use blitz_core::{Data, Kind};
use blitz_sync::{Local, MediaList, News};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct Machine(Arc<Mutex<Inside>>);

pub struct Inside {
    pub ledger: Ledger,
    pub outbox: Vec<Change>,
    pub room: String,
    pub seq: i64,
    pub files: HashMap<Id, Vec<u8>>,
    pub news: Vec<News>,
}

impl Machine {
    pub fn new(device: &str) -> Machine {
        Machine(Arc::new(Mutex::new(Inside {
            ledger: Ledger::new(device),
            outbox: Vec::new(),
            room: String::new(),
            seq: 0,
            files: HashMap::new(),
            news: Vec::new(),
        })))
    }

    pub fn look(&self) -> MutexGuard<'_, Inside> {
        self.0.lock().unwrap()
    }

    pub fn write(&self, writes: Vec<Write>) {
        let mut m = self.look();
        let commit = m.ledger.commit(now(), "b".into(), writes);
        m.outbox.extend(commit.changes);
    }

    pub fn add(&self, id: &str, title: &str) {
        let task = Task { id: id.into(), created: Some(1), title: title.into(), ..Task::default() };
        self.write(vec![Write::put(task)]);
    }

    pub fn edit(&self, id: &str, change: impl FnOnce(&mut Task)) {
        let mut task = self.data().tasks[id].clone();
        change(&mut task);
        self.write(vec![Write::put(task)]);
    }

    pub fn data(&self) -> Data {
        self.look().ledger.data().clone()
    }

    pub fn title(&self, id: &str) -> Option<String> {
        self.look().ledger.data().tasks.get(id).map(|t| t.title.clone())
    }

    pub fn state(&self) -> Option<SyncState> {
        self.look().news.iter().rev().find_map(|n| if let News::State(s) = n { Some(s.clone()) } else { None })
    }

    /// Đã gửi hết và đang nghỉ.
    pub fn settled(&self) -> bool {
        self.look().outbox.is_empty() && matches!(self.state(), Some(SyncState::Synced(_)))
    }
}

/// Đợi cho tới khi điều kiện đúng, tối đa 15 giây.
#[track_caller]
pub fn wait(what: &str, ready: impl Fn() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(start.elapsed() < Duration::from_secs(15), "đợi mãi không thấy: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

impl Local for Machine {
    fn place(&self) -> Result<(String, i64), Oops> {
        let m = self.look();
        Ok((m.room.clone(), m.seq))
    }

    fn joined(&self, room: &str) -> Result<(), Oops> {
        self.look().room = room.into();
        Ok(())
    }

    fn receive(&self, changes: Vec<Change>, seq: i64) -> Result<(), Oops> {
        let mut m = self.look();
        m.ledger.merge(now(), changes);
        m.seq = seq;
        Ok(())
    }

    fn outbox(&self, limit: usize) -> Result<Vec<Change>, Oops> {
        Ok(self.look().outbox.iter().take(limit).cloned().collect())
    }

    fn mark_sent(&self, stamps: &[Stamp]) -> Result<(), Oops> {
        self.look().outbox.retain(|c| !stamps.contains(&c.at));
        Ok(())
    }

    fn everything(&self) -> Result<Vec<Stored>, Oops> {
        Ok(self.look().ledger.all_stored().collect())
    }

    fn media(&self) -> Result<MediaList, Oops> {
        let m = self.look();
        let gone = m.ledger.all_stored().filter(|s| s.kind == Kind::Media && s.fields["created"].is_null());
        Ok(MediaList { gone: gone.map(|s| s.id).collect(), keep: m.ledger.data().media.keys().cloned().collect() })
    }

    fn media_has(&self, id: &str) -> bool {
        self.look().files.contains_key(id)
    }

    fn media_get(&self, id: &str) -> Result<Option<Vec<u8>>, Oops> {
        Ok(self.look().files.get(id).cloned())
    }

    fn media_put(&self, id: &str, bytes: Vec<u8>) -> Result<(), Oops> {
        self.look().files.insert(id.into(), bytes);
        Ok(())
    }

    fn news(&self, news: News) {
        self.look().news.push(news);
    }
}
