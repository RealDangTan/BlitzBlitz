use blitz_core::ledger::{Commit, Ledger, Write};
use blitz_core::model::Task;
use blitz_core::time::{Clock, Millis};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::Store;

/// Thư mục tạm trong `.tools/tmp`, tự xóa khi xong.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new() -> Dir {
        static N: AtomicU32 = AtomicU32::new(0);
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.tools/tmp");
        let dir = base.join(format!("store {} {} thử", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub const NOW: Millis = 1_798_077_605_000;

pub fn clock(after_minutes: i64) -> Clock {
    Clock::new(NOW + after_minutes * 60_000, 420)
}

pub fn task(id: &str, title: &str) -> Task {
    Task { id: id.into(), created: Some(NOW), title: title.into(), ..Task::default() }
}

/// Một máy: sổ cái trong bộ nhớ và phần đã cất.
pub struct Pc {
    pub store: Store,
    pub ledger: Ledger,
    now: Millis,
}

impl Pc {
    pub fn open(dir: &Path) -> Pc {
        let store = Store::open(dir).unwrap();
        let mut ledger = Ledger::new(store.device_id());
        ledger.load(store.load().unwrap());
        Pc { store, ledger, now: NOW }
    }

    pub fn write(&mut self, batch: &str, writes: Vec<Write>) -> Commit {
        self.now += 1000;
        let commit = self.ledger.commit(self.now, batch.into(), writes);
        self.store.save(&commit).unwrap();
        commit
    }

    pub fn put(&mut self, batch: &str, t: Task) -> Commit {
        self.write(batch, vec![Write::put(t)])
    }

    pub fn title(&self, id: &str) -> Option<&str> {
        self.ledger.data().tasks.get(id).map(|t| t.title.as_str())
    }
}
