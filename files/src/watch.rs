//! Báo khi nội dung một Linked folder thay đổi.

use crate::browse::is_generated;
use crate::error::{Error, Result};
use blitz_core::model::Id;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

/// Đợi yên chừng này rồi mới báo, để chép 50 ảnh chỉ thành một lần báo.
const QUIET: Duration = Duration::from_millis(400);
/// Thay đổi liên tục không dứt thì vẫn báo sau chừng này.
const PATIENCE: Duration = Duration::from_secs(3);
/// Cách bao lâu thì xem lại thư mục nào vừa biến mất hoặc vừa quay lại.
const CHECK: Duration = Duration::from_secs(2);

enum Message {
    Set(Vec<(Id, PathBuf)>),
    Changed(Id),
    /// Windows thôi theo dõi thư mục này, thường vì nó vừa bị xóa hoặc ổ đĩa vừa bị rút.
    Lost(Id),
    Stop,
}

/// Theo dõi các Linked folder cho tới khi bị hủy.
pub struct Watcher {
    tell: Sender<Message>,
}

impl Watcher {
    /// `changed` nhận id của Project có nội dung vừa đổi, kể cả khi thư mục biến mất hoặc quay lại. Nó được gọi
    /// trên luồng riêng của bộ theo dõi, nên việc nặng thì chuyển sang luồng khác.
    pub fn new(changed: impl Fn(Id) + Send + 'static) -> Result<Watcher> {
        let (tell, hear) = channel();
        let back = tell.clone();
        thread::Builder::new()
            .name("linked folder".into())
            .spawn(move || run(&hear, &back, changed))
            .map_err(Error::Watch)?;
        Ok(Watcher { tell })
    }

    /// Đặt trọn danh sách cần theo dõi. Thư mục không có trong danh sách thì thôi theo dõi; thư mục chưa cắm vào
    /// máy thì cứ đưa vào, khi nào có sẽ được báo.
    pub fn set(&self, folders: Vec<(Id, PathBuf)>) {
        let _ = self.tell.send(Message::Set(folders));
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.tell.send(Message::Stop);
    }
}

struct Spot {
    root: PathBuf,
    /// `None` khi thư mục đang không có ở đó.
    live: Option<RecommendedWatcher>,
}

struct Wait {
    first: Instant,
    last: Instant,
}

impl Wait {
    fn due(&self) -> Instant {
        (self.last + QUIET).min(self.first + PATIENCE)
    }
}

fn run(hear: &Receiver<Message>, back: &Sender<Message>, changed: impl Fn(Id)) {
    let mut spots: HashMap<Id, Spot> = HashMap::new();
    let mut waiting: HashMap<Id, Wait> = HashMap::new();
    let mut check = Instant::now() + CHECK;
    loop {
        let wake = waiting.values().map(Wait::due).fold(check, Instant::min);
        let heard = hear.recv_timeout(wake.saturating_duration_since(Instant::now()));
        let now = Instant::now();
        let mut touch = |id: Id| {
            waiting.entry(id).and_modify(|w| w.last = now).or_insert(Wait { first: now, last: now });
        };
        match heard {
            Ok(Message::Set(folders)) => {
                let folders: HashMap<Id, PathBuf> = folders.into_iter().collect();
                spots.retain(|id, spot| folders.get(id) == Some(&spot.root));
                for (id, root) in folders {
                    spots.entry(id).or_insert_with_key(|id| Spot { live: watch(id, &root, back), root });
                }
            }
            Ok(Message::Changed(id)) => touch(id),
            Ok(Message::Lost(id)) => {
                if let Some(spot) = spots.get_mut(&id) {
                    spot.live = None;
                    touch(id);
                }
            }
            Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if now >= check {
            for (id, spot) in &mut spots {
                match (spot.live.is_some(), spot.root.is_dir()) {
                    (true, false) => spot.live = None,
                    (false, true) => {
                        spot.live = watch(id, &spot.root, back);
                        if spot.live.is_none() {
                            continue;
                        }
                    }
                    _ => continue,
                }
                touch(id.clone());
            }
            check = Instant::now() + CHECK;
        }
        let ready: Vec<Id> = waiting.iter().filter(|(_, w)| w.due() <= now).map(|(id, _)| id.clone()).collect();
        for id in ready {
            waiting.remove(&id);
            if spots.contains_key(&id) {
                changed(id);
            }
        }
    }
}

fn watch(id: &Id, root: &Path, tell: &Sender<Message>) -> Option<RecommendedWatcher> {
    if !root.is_dir() {
        return None;
    }
    // macOS báo đường dẫn thật, nên thư mục mở qua một lối tắt thì phải giải lối tắt đó trước khi so.
    let home = if cfg!(target_os = "macos") { root.canonicalize().ok()? } else { root.to_owned() };
    let (tell, id) = (tell.clone(), id.clone());
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let message = match event {
            Err(_) => Message::Lost(id.clone()),
            Ok(e) if matches!(e.kind, EventKind::Remove(_)) && e.paths.contains(&home) => Message::Lost(id.clone()),
            Ok(e) if matters(&home, &e) => Message::Changed(id.clone()),
            Ok(_) => return,
        };
        let _ = tell.send(message);
    })
    .ok()?;
    watcher.watch(root, RecursiveMode::Recursive).ok()?;
    Some(watcher)
}

/// Bỏ qua việc mở file để đọc, và mọi thứ trong thư mục tự sinh. Hệ thống báo bị sót thì coi như có thay đổi.
fn matters(home: &Path, event: &Event) -> bool {
    let shown = |p: &PathBuf| {
        let rel = p.strip_prefix(home).unwrap_or(p);
        !rel.iter().any(|part| is_generated(&part.to_string_lossy()))
    };
    event.need_rescan() || (!event.kind.is_access() && event.paths.iter().any(shown))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Dir;
    use std::fs;

    fn watching(folders: &[(&str, PathBuf)]) -> (Watcher, Receiver<Id>) {
        // macOS còn kể lại những thay đổi vừa xong trước lúc bắt đầu theo dõi.
        if cfg!(target_os = "macos") {
            thread::sleep(Duration::from_millis(1500));
        }
        let (tx, rx) = channel();
        let w = Watcher::new(move |id| tx.send(id).unwrap()).unwrap();
        w.set(folders.iter().map(|(id, p)| (Id::from(*id), p.clone())).collect());
        thread::sleep(Duration::from_millis(200));
        (w, rx)
    }

    fn quiet(rx: &Receiver<Id>) -> bool {
        rx.recv_timeout(Duration::from_millis(900)).is_err()
    }

    #[test]
    fn a_burst_of_changes_is_reported_once_for_the_right_project() {
        let dir = Dir::new();
        dir.write("Quán Gió/ảnh/cũ.png", b"x");
        dir.write("Khác/a.txt", b"x");
        let (w, rx) = watching(&[("gio", dir.path("Quán Gió")), ("khac", dir.path("Khác"))]);
        for n in 0..30 {
            dir.write(&format!("Quán Gió/ảnh/{n}.png"), b"moi");
        }
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "gio");
        assert!(quiet(&rx));

        w.set(vec![("khac".into(), dir.path("Khác"))]);
        thread::sleep(Duration::from_millis(100));
        dir.write("Quán Gió/thêm.png", b"x");
        assert!(quiet(&rx));
        fs::rename(dir.path("Khác/a.txt"), dir.path("Khác/b.txt")).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "khac");
    }

    #[test]
    fn generated_folders_are_ignored() {
        let dir = Dir::new();
        dir.write("mã/target/debug/a", b"x");
        dir.write("mã/main.rs", b"x");
        let (_w, rx) = watching(&[("ma", dir.path("mã"))]);
        dir.write("mã/target/debug/b", b"x");
        dir.write("mã/.git/index", b"x");
        assert!(quiet(&rx));
        dir.write("mã/main.rs", b"fn main() {}");
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "ma");
    }

    #[test]
    fn a_folder_that_disappears_and_comes_back_is_watched_again() {
        let dir = Dir::new();
        dir.write("ổ rời/a.png", b"x");
        let (_w, rx) = watching(&[("o", dir.path("ổ rời")), ("chua", dir.path("chưa cắm"))]);
        let wait = Duration::from_secs(6);
        fs::rename(dir.path("ổ rời"), dir.path("cất đi")).unwrap();
        assert_eq!(rx.recv_timeout(wait).unwrap(), "o");
        fs::rename(dir.path("cất đi"), dir.path("ổ rời")).unwrap();
        assert_eq!(rx.recv_timeout(wait).unwrap(), "o");
        dir.write("ổ rời/b.png", b"x");
        assert_eq!(rx.recv_timeout(wait).unwrap(), "o");

        fs::remove_dir_all(dir.path("ổ rời")).unwrap();
        assert_eq!(rx.recv_timeout(wait).unwrap(), "o");
        assert!(quiet(&rx));
        dir.write("chưa cắm/c.png", b"x");
        assert_eq!(rx.recv_timeout(wait).unwrap(), "chua");
    }
}
