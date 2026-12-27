//! Tải một file lớn: đứt mạng thì tải tiếp từ chỗ dở, và chỉ nhận khi đúng băm đã ghim.

use crate::Stop;
use crate::net::agent;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug)]
pub(crate) enum Lost {
    Stopped,
    /// Một lượt tải khác đang chạy.
    Busy,
    /// Mất mạng. Phần đã tải vẫn còn.
    Offline,
    /// Máy chủ không còn file này.
    Gone,
    /// Nội dung không đúng băm, đã bỏ.
    Wrong,
    Disk(io::Error),
}

/// Chờ bao lâu giữa hai lần thử, và im lặng bao lâu thì coi là đứt.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pace {
    pub pause: Duration,
    pub silence: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self { pause: Duration::from_secs(1), silence: Duration::from_secs(30) }
    }
}

/// Số lần thử liền nhau mà không nhận thêm được gì thì thôi.
const TRIES: u32 = 4;

pub(crate) fn part_of(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_owned();
    name.push(".part");
    name.into()
}

/// `seen` được gọi với số byte đang có, kể cả phần đã tải từ lần trước.
pub(crate) fn fetch(item: &Item, dest: &Path, pace: Pace, stop: &Stop, seen: &mut dyn FnMut(u64)) -> Result<(), Lost> {
    let part = part_of(dest);
    let mut file =
        OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&part).map_err(Lost::Disk)?;
    file.try_lock().map_err(|e| match e {
        TryLockError::WouldBlock => Lost::Busy,
        TryLockError::Error(e) => Lost::Disk(e),
    })?;
    let mut have = file.metadata().map_err(Lost::Disk)?.len();
    if have > item.bytes {
        restart(&mut file, &mut have)?;
    }
    seen(have);
    let mut idle = 0;
    while have < item.bytes {
        if stop.is_on() {
            return Err(Lost::Stopped);
        }
        let before = have;
        let end = pull(item, &mut file, &mut have, pace, stop, seen);
        match end {
            Ok(()) | Err(Lost::Offline) => {}
            Err(other) => return Err(other),
        }
        idle = if have > before { 0 } else { idle + 1 };
        if idle == TRIES {
            return Err(Lost::Offline);
        }
        if have < item.bytes {
            rest(pace.pause * idle.max(1), stop);
        }
    }

    let sum = hash(&mut file, stop)?;
    drop(file);
    if sum != item.sha256 {
        fs::remove_file(&part).map_err(Lost::Disk)?;
        return Err(Lost::Wrong);
    }
    fs::rename(&part, dest).map_err(Lost::Disk)
}

/// File này đã nằm đủ trên máy, và đúng băm.
pub(crate) fn is_whole(item: &Item, file: &Path) -> bool {
    let Ok(mut file) = File::open(file) else { return false };
    file.metadata().is_ok_and(|m| m.len() == item.bytes) && hash(&mut file, &Stop::new()).is_ok_and(|sum| sum == item.sha256)
}

fn restart(file: &mut File, have: &mut u64) -> Result<(), Lost> {
    *have = 0;
    file.set_len(0).map_err(Lost::Disk)
}

fn rest(time: Duration, stop: &Stop) {
    let end = Instant::now() + time;
    while Instant::now() < end && !stop.is_on() {
        thread::sleep(Duration::from_millis(50).min(time));
    }
}

fn hash(file: &mut File, stop: &Stop) -> Result<String, Lost> {
    file.seek(SeekFrom::Start(0)).map_err(Lost::Disk)?;
    let mut sum = Sha256::new();
    let mut block = vec![0; 1 << 20];
    loop {
        if stop.is_on() {
            return Err(Lost::Stopped);
        }
        match file.read(&mut block).map_err(Lost::Disk)? {
            0 => return Ok(sum.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => sum.update(&block[..n]),
        }
    }
}

enum Piece {
    /// Máy chủ bắt đầu gửi từ byte này.
    From(u64),
    Bytes(Vec<u8>),
    Gone,
}

/// Một lần nối tới máy chủ. Mạng nằm ở luồng riêng để bấm dừng là dừng ngay, không phải đợi nó trả lời.
fn pull(
    item: &Item,
    file: &mut File,
    have: &mut u64,
    pace: Pace,
    stop: &Stop,
    seen: &mut dyn FnMut(u64),
) -> Result<(), Lost> {
    let (tx, rx) = sync_channel(16);
    let (url, from) = (item.url.clone(), *have);
    thread::spawn(move || read(&url, from, pace, &tx));
    let mut last = Instant::now();
    loop {
        if stop.is_on() {
            return Err(Lost::Stopped);
        }
        let Some(piece) = next(&rx) else {
            // hai lần chờ: một cho máy chủ trả lời, một cho luồng kia tự nhận ra là đã đứt
            if last.elapsed() > pace.silence * 2 {
                return Err(Lost::Offline);
            }
            continue;
        };
        last = Instant::now();
        match piece {
            Err(()) => return Ok(()),
            Ok(Piece::Gone) => return Err(Lost::Gone),
            Ok(Piece::From(at)) if at == *have => {
                file.seek(SeekFrom::Start(at)).map_err(Lost::Disk)?;
            }
            // máy chủ không chịu gửi tiếp từ chỗ dở
            Ok(Piece::From(0)) => {
                restart(file, have)?;
                file.seek(SeekFrom::Start(0)).map_err(Lost::Disk)?;
            }
            Ok(Piece::From(_)) => return Ok(()),
            Ok(Piece::Bytes(b)) => {
                if *have + b.len() as u64 > item.bytes {
                    // dài hơn file đã ghim: không phải file cần tải
                    restart(file, have)?;
                    return Err(Lost::Wrong);
                }
                file.write_all(&b).map_err(Lost::Disk)?;
                *have += b.len() as u64;
                seen(*have);
            }
        }
    }
}

/// Mẩu kế tiếp. `None` là chưa có gì, `Some(Err)` là luồng kia đã xong hoặc đã đứt.
fn next(rx: &Receiver<Piece>) -> Option<Result<Piece, ()>> {
    match rx.recv_timeout(Duration::from_millis(100)) {
        Ok(p) => Some(Ok(p)),
        Err(RecvTimeoutError::Timeout) => None,
        Err(RecvTimeoutError::Disconnected) => Some(Err(())),
    }
}

fn read(url: &str, from: u64, pace: Pace, tx: &SyncSender<Piece>) {
    // GitHub và Hugging Face đều chuyển sang một địa chỉ tải khác.
    let mut request = agent(url, pace.silence, pace.silence, 10).get(url);
    if from > 0 {
        request = request.header("Range", format!("bytes={from}-"));
    }
    let Ok(response) = request.call() else { return };
    let start = match response.status().as_u16() {
        200 => 0,
        206 => {
            let range = response.headers().get("content-range").and_then(|v| v.to_str().ok());
            let start = range.and_then(|r| r.strip_prefix("bytes ")?.split('-').next()?.parse().ok());
            let Some(start) = start else { return };
            start
        }
        // quá tải hoặc lỗi tạm thời thì thử lại sau; các mã 4xx khác thì thử lại cũng vậy
        408 | 416 | 429 | 500..=599 => return,
        _ => return drop(tx.send(Piece::Gone)),
    };
    if tx.send(Piece::From(start)).is_err() {
        return;
    }
    let mut body = response.into_body().into_reader();
    let mut block = vec![0; 64 << 10];
    while let Ok(n) = body.read(&mut block) {
        if n == 0 || tx.send(Piece::Bytes(block[..n].to_vec())).is_err() {
            return;
        }
    }
}

/// Máy chủ HTTP nhỏ chạy ngay trong test.
#[cfg(test)]
pub(crate) mod server {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    #[derive(Clone, Copy, Debug)]
    pub enum Act {
        /// Gửi đủ, tôn trọng `Range`.
        Whole,
        /// Gửi bấy nhiêu byte rồi ngắt.
        Cut(usize),
        /// Gửi bấy nhiêu byte rồi im.
        Hang(usize),
        /// Gửi lại từ đầu dù được hỏi từ giữa.
        IgnoreRange,
        Status(u16),
    }

    pub struct Server {
        pub url: String,
        /// Byte bắt đầu của từng lượt hỏi.
        pub asked: Arc<Mutex<Vec<usize>>>,
    }

    /// Mỗi lượt nối dùng một `acts`, hết thì lặp lại cái cuối.
    pub fn serve(body: Vec<u8>, acts: &[Act]) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(vec![]));
        let (log, acts) = (asked.clone(), acts.to_vec());
        thread::spawn(move || {
            for (n, stream) in listener.incoming().enumerate() {
                let mut stream = stream.unwrap();
                let mut from = 0;
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    let line = line.unwrap_or_default().to_lowercase();
                    if let Some(r) = line.strip_prefix("range: bytes=") {
                        from = r.trim_end_matches('-').parse().unwrap();
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                log.lock().unwrap().push(from);
                let act = acts[n.min(acts.len() - 1)];
                if let Act::Status(code) = act {
                    let _ = write!(stream, "HTTP/1.1 {code} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }
                let from = if matches!(act, Act::IgnoreRange) { 0 } else { from };
                let rest = &body[from.min(body.len())..];
                let head = if from > 0 { format!("206 Partial\r\nContent-Range: bytes {from}-{}/{}", body.len() - 1, body.len()) } else { "200 OK".into() };
                let _ = write!(stream, "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len());
                let _ = match act {
                    Act::Cut(n) | Act::Hang(n) => stream.write_all(&rest[..n.min(rest.len())]),
                    _ => stream.write_all(rest),
                };
                if matches!(act, Act::Hang(_)) {
                    thread::spawn(move || {
                        thread::sleep(Duration::from_secs(20));
                        drop(stream);
                    });
                }
            }
        });
        Server { url, asked }
    }
}

#[cfg(test)]
mod tests {
    use super::server::{Act, serve};
    use super::*;

    const FAST: Pace = Pace { pause: Duration::from_millis(5), silence: Duration::from_secs(5) };

    fn body() -> Vec<u8> {
        (0..300_000u32).flat_map(|n| n.to_le_bytes()).collect()
    }

    fn item(url: &str, body: &[u8]) -> Item {
        let sha256 = Sha256::digest(body).iter().map(|b| format!("{b:02x}")).collect();
        Item { url: url.into(), bytes: body.len() as u64, sha256 }
    }

    fn dest(name: &str) -> PathBuf {
        crate::temp(&format!("fetch {name}")).join("file")
    }

    #[test]
    fn a_broken_download_goes_on_from_where_it_stopped() {
        let body = body();
        let s = serve(body.clone(), &[Act::Cut(400_000), Act::Status(503), Act::Cut(100_000), Act::Whole]);
        let dest = dest("resume");
        let mut last = 0;
        fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |n| {
            assert!(n >= last);
            last = n;
        })
        .unwrap();
        assert_eq!(fs::read(&dest).unwrap(), body);
        assert_eq!(last, body.len() as u64);
        assert!(!part_of(&dest).exists());
        let asked = s.asked.lock().unwrap().clone();
        assert_eq!(asked.len(), 4);
        assert!(asked[1] > 0 && asked[2] == asked[1] && asked[3] > asked[2], "{asked:?}");
    }

    #[test]
    fn a_later_run_uses_what_the_first_one_left() {
        let body = body();
        let dest = dest("later");
        let s = serve(body.clone(), &[Act::Cut(200_000), Act::Status(500)]);
        assert!(matches!(fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |_| {}), Err(Lost::Offline)));
        let left = fs::metadata(part_of(&dest)).unwrap().len();
        assert!(left > 0);
        let s = serve(body.clone(), &[Act::Whole]);
        fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |_| {}).unwrap();
        assert_eq!(*s.asked.lock().unwrap(), [left as usize]);
        assert_eq!(fs::read(&dest).unwrap(), body);
    }

    #[test]
    fn a_server_that_cannot_resume_starts_over() {
        let body = body();
        let dest = dest("restart");
        let s = serve(body.clone(), &[Act::Cut(200_000), Act::IgnoreRange]);
        fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |_| {}).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), body);
    }

    #[test]
    fn a_wrong_file_is_thrown_away() {
        let body = body();
        let mut other = body.clone();
        other[7] ^= 1;
        let dest = dest("wrong");
        let s = serve(other, &[Act::Whole]);
        assert!(matches!(fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |_| {}), Err(Lost::Wrong)));
        assert!(!dest.exists() && !part_of(&dest).exists());
        // dài hơn đã ghim thì không ghi tiếp, để không đầy ổ đĩa
        let s = serve([body.clone(), body.clone()].concat(), &[Act::Whole]);
        assert!(matches!(fetch(&item(&s.url, &body), &dest, FAST, &Stop::new(), &mut |_| {}), Err(Lost::Wrong)));
        assert!(!dest.exists());
    }

    #[test]
    fn a_missing_file_is_not_retried() {
        let s = serve(vec![], &[Act::Status(404)]);
        let got = fetch(&item(&s.url, &body()), &dest("gone"), FAST, &Stop::new(), &mut |_| {});
        assert!(matches!(got, Err(Lost::Gone)));
        assert_eq!(s.asked.lock().unwrap().len(), 1);
    }

    #[test]
    fn stopping_is_immediate_and_keeps_what_was_fetched() {
        let body = body();
        let dest = dest("stop");
        let s = serve(body.clone(), &[Act::Hang(150_000)]);
        let stop = Stop::new();
        let button = stop.clone();
        let start = Instant::now();
        let got = fetch(&item(&s.url, &body), &dest, FAST, &stop, &mut |n| {
            if n > 0 {
                button.stop();
            }
        });
        assert!(matches!(got, Err(Lost::Stopped)));
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(fs::metadata(part_of(&dest)).unwrap().len() > 0);
    }

    #[test]
    fn two_downloads_of_one_file_do_not_mix() {
        let body = body();
        let dest = dest("busy");
        let s = serve(body.clone(), &[Act::Hang(150_000)]);
        let (item, stop) = (item(&s.url, &body), Stop::new());
        thread::scope(|scope| {
            let (tx, rx) = sync_channel(100);
            scope.spawn(|| fetch(&item, &dest, FAST, &stop, &mut move |n| {
                let _ = tx.try_send(n);
            }));
            while rx.recv().unwrap() == 0 {}
            assert!(matches!(fetch(&item, &dest, FAST, &Stop::new(), &mut |_| {}), Err(Lost::Busy)));
            stop.stop();
        });
    }
}
