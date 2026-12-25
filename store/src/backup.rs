//! Sao lưu và lấy lại.
//!
//! Mỗi bản sao lưu là một file SQLite đầy đủ. Ảnh nằm chung trong một thư mục cạnh đó vì chúng không bao giờ
//! đổi, nên mỗi ngày chỉ phải chép ảnh mới.

use crate::error::{Error, Result, at};
use crate::media::{self, copy_missing, longer};
use crate::{DEVICE, FILE, Store, cells, inspect, put, upgrade, write};
use blitz_core::Kind;
use blitz_core::ledger::{Change, Commit, Ledger, Stored, Touched, Write};
use blitz_core::model::Id;
use blitz_core::time::{Clock, Millis};
use chrono::{DateTime, FixedOffset};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// Giữ chừng này bản hằng ngày gần nhất, và chừng này bản cất trước khi lấy lại.
const KEEP: usize = 14;
const KEEP_UNDO: usize = 5;

const NAME: &str = "BlitzBlitz ";
const UNDO: &str = "trước khi lấy lại ";
const TIME: &str = "%Y-%m-%d %H.%M.%S %z";
/// Khác tên với kho ảnh thật, phòng khi người dùng chọn sao lưu vào đúng thư mục dữ liệu.
const MEDIA: &str = "blitz-media";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Backup {
    pub path: PathBuf,
    pub at: Millis,
    /// Bản app tự cất ngay trước một lần lấy lại, để đổi ý được.
    pub before_restore: bool,
}

/// Sao lưu dữ liệu trong `data_dir` vào `to`, rồi bỏ những bản quá cũ. Chạy được khi app đang mở và đang ghi,
/// không cần giữ [`Store`].
pub fn backup(data_dir: &Path, to: &Path, clock: Clock) -> Result<Backup> {
    let made = make(data_dir, to, clock, false)?;
    // Bản mới đã nằm yên; bản cũ chưa xóa được thì lần sau xóa.
    let _ = prune(to);
    Ok(made)
}

/// Các bản sao lưu trong một thư mục, mới nhất trước. Thư mục chưa có thì trống.
pub fn backups(dir: &Path) -> Result<Vec<Backup>> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        r => r.map_err(at(dir))?,
    };
    let mut out: Vec<Backup> = entries.flatten().filter_map(|e| parse(&e.path())).collect();
    out.sort_by(|a, b| (b.at, &b.path).cmp(&(a.at, &a.path)));
    Ok(out)
}

/// Khi [`Store::open`] báo file hỏng: đổi tên file đó sang một bên để mở được dữ liệu mới rồi lấy lại từ bản
/// sao lưu. Không xóa gì. Trả về chỗ mới của file hỏng.
pub fn set_aside(data_dir: &Path, clock: Clock) -> Result<PathBuf> {
    let from = data_dir.join(FILE);
    let (to, _) = free_name(data_dir, clock, "blitz hỏng ");
    for tail in ["-wal", "-shm", ""] {
        match fs::rename(longer(&from, tail), longer(&to, tail)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && !tail.is_empty() => {}
            r => r.map_err(at(&from))?,
        }
    }
    Ok(to)
}

impl Store {
    /// Đưa dữ liệu về đúng như trong bản sao lưu `from`.
    ///
    /// Trước tiên dữ liệu đang có được cất thành một bản riêng trong `keep_in`. Sau đó mọi khác biệt được ghi
    /// như một thao tác bình thường mang số `batch`, trong một transaction: hỏng giữa chừng thì chưa có gì
    /// đổi, hoàn tác được, và các máy đang ghép cũng quay về theo thay vì ghi đè ngược lại.
    ///
    /// Cài đặt riêng của máy được giữ nguyên, chỉ lấy lại những mục đang thiếu.
    pub fn restore(&mut self, ledger: &mut Ledger, from: &Path, keep_in: &Path, clock: Clock, batch: Id) -> Result<Commit> {
        let old = self.read_backup(from)?;
        make(&self.dir, keep_in, clock, true)?;
        let _ = prune(keep_in);

        let mut then = Ledger::new("");
        then.load(old.cells.iter().cloned());
        let photos = from.parent().unwrap_or(Path::new(".")).join(MEDIA);
        copy_missing(&photos, &self.media_dir(), |id| then.data().media.contains_key(id))?;

        let mut next = ledger.clone();
        let commit = turn_back(&mut next, &old.cells, &then, clock.now, batch);
        let tx = self.db.transaction()?;
        write(&tx, &commit.changes, false)?;
        for (key, value) in &old.settings {
            let mine = key.starts_with("sync") || [DEVICE, media::ORPHANS].contains(&key.as_str());
            let have = tx.prepare_cached("SELECT 1 FROM kv WHERE key = ?1")?.exists([key])?;
            if !mine && !have {
                put(&tx, key, value)?;
            }
        }
        tx.commit()?;
        *ledger = next;
        Ok(commit)
    }

    /// Đọc qua một bản chép tạm, để không bao giờ ghi gì vào bản sao lưu dù nó thuộc phiên bản cũ hơn.
    fn read_backup(&self, from: &Path) -> Result<Old> {
        let tmp = self.dir.join("restore.part");
        // Không dùng `fs::copy`: nó chép cả thuộc tính chỉ đọc, làm bản tạm không mở để nâng cấp được.
        fs::read(from).and_then(|bytes| fs::write(&tmp, bytes)).map_err(at(from))?;
        let read = || {
            let mut db = Connection::open_with_flags(&tmp, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            if inspect(&db, "integrity_check")? == 0 {
                return Err(Error::BadBackup);
            }
            upgrade(&mut db)?;
            let settings = db
                .prepare("SELECT key, value FROM kv")?
                .query_map([], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .filter_map(|(k, v)| Some((k, serde_json::from_str(&v).ok()?)))
                .collect();
            Ok(Old { cells: cells(&db)?, settings })
        };
        let old = read();
        let _ = fs::remove_file(&tmp);
        old.map_err(|e| if matches!(e, Error::Broken) { Error::BadBackup } else { e })
    }
}

struct Old {
    cells: Vec<Stored>,
    settings: Vec<(String, Value)>,
}

/// Ghi vào `now` những thay đổi biến nó thành `then`.
fn turn_back(now: &mut Ledger, cells: &[Stored], then: &Ledger, at: Millis, batch: Id) -> Commit {
    // Bản ghi mà máy này chưa từng có thì giữ dấu thời gian cũ: lấy lại trên một máy mới rồi ghép với điện
    // thoại thì những gì đã sửa trên điện thoại sau bản sao lưu vẫn thắng.
    let mut missing = Vec::new();
    for s in cells.iter().filter(|s| now.stored(s.kind, &s.id).is_none()) {
        for (field, stamp) in &s.stamps {
            missing.push(Change {
                at: stamp.clone(),
                kind: s.kind,
                id: s.id.clone(),
                field: field.clone(),
                value: s.fields[field].clone(),
                prev: Value::Null,
                batch: batch.clone(),
            });
        }
    }
    let mut changes = now.merge(at, missing).changes;

    let mut writes: Vec<Write> = Vec::new();
    for r in then.data().records() {
        if now.data().get(r.kind(), r.id()).as_ref() != Some(&r) {
            writes.push(Write::put(r));
        }
    }
    for r in now.data().records() {
        if then.data().get(r.kind(), r.id()).is_none() {
            writes.push(Write::Gone(r.kind(), r.id().to_owned()));
        }
    }
    // Dấu thời gian chỉ đếm được tới 99.999 trong một mili giây, nên chia nhỏ ra nhiều mili giây.
    for (n, part) in writes.chunks(500).enumerate() {
        changes.extend(now.commit(at + n as i64, batch.clone(), part.to_vec()).changes);
    }

    let keys: BTreeSet<(Kind, &Id)> = changes.iter().map(|c| (c.kind, &c.id)).collect();
    let touched =
        keys.into_iter().map(|(kind, id)| Touched { kind, id: id.clone(), now: now.data().get(kind, id) }).collect();
    Commit { batch, changes, touched }
}

fn make(data_dir: &Path, to: &Path, clock: Clock, before_restore: bool) -> Result<Backup> {
    fs::create_dir_all(to).map_err(at(to))?;
    let (path, at_ms) = free_name(to, clock, &format!("{NAME}{}", if before_restore { UNDO } else { "" }));
    let tmp = path.with_extension("part");
    let copy = || {
        let _ = fs::remove_file(&tmp);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let live = Connection::open_with_flags(data_dir.join(FILE), flags)?;
        live.busy_timeout(std::time::Duration::from_secs(5))?;
        live.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
        inspect(&Connection::open_with_flags(&tmp, OpenFlags::SQLITE_OPEN_READ_ONLY)?, "integrity_check")?;
        // SQLite không tự đẩy bản chép xuống đĩa. Ảnh chép xong rồi file mới mang tên thật, nên thấy tên đó là
        // bản sao lưu đã đủ.
        File::options().write(true).open(&tmp).and_then(|f| f.sync_all()).map_err(at(&tmp))?;
        copy_missing(&data_dir.join("media"), &to.join(MEDIA), |_| true)?;
        fs::rename(&tmp, &path).map_err(at(&path))
    };
    copy().inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    Ok(Backup { path, at: at_ms, before_restore })
}

/// Bỏ các bản quá cũ và bản làm dở, rồi bỏ những ảnh mà không bản nào còn lại dùng.
fn prune(dir: &Path) -> Result<()> {
    for file in fs::read_dir(dir).map_err(at(dir))?.flatten() {
        if file.file_name().to_str().is_some_and(|n| n.starts_with(NAME) && n.ends_with(".part")) {
            let _ = fs::remove_file(file.path());
        }
    }
    let (undo, daily): (Vec<_>, Vec<_>) = backups(dir)?.into_iter().partition(|b| b.before_restore);
    let old: Vec<_> = daily.iter().skip(KEEP).chain(undo.iter().skip(KEEP_UNDO)).collect();
    if old.is_empty() {
        return Ok(());
    }
    for b in old {
        fs::remove_file(&b.path).map_err(at(&b.path))?;
    }
    let mut used = HashSet::new();
    for b in backups(dir)? {
        // Một bản không đọc được thì không biết nó cần ảnh nào, nên giữ hết.
        let Ok(ids) = media_ids(&b.path) else { return Ok(()) };
        used.extend(ids);
    }
    for (id, path) in media::files(&dir.join(MEDIA))? {
        if !used.contains(&id) {
            fs::remove_file(&path).map_err(at(&path))?;
        }
    }
    Ok(())
}

fn media_ids(backup: &Path) -> Result<Vec<Id>> {
    let db = Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut query = db.prepare("SELECT DISTINCT id FROM cells WHERE kind = ?1")?;
    let ids = query.query_map([Kind::Media.as_str()], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

/// Tên file theo giờ trên đồng hồ của người dùng, để họ tự tìm được trong File Explorer.
fn free_name(dir: &Path, clock: Clock, prefix: &str) -> (PathBuf, Millis) {
    let zone = FixedOffset::east_opt(clock.tz * 60).unwrap_or(FixedOffset::east_opt(0).expect("UTC luôn có"));
    let mut second = clock.now.div_euclid(1000);
    loop {
        let time = DateTime::from_timestamp(second, 0).unwrap_or_default().with_timezone(&zone);
        let path = dir.join(format!("{prefix}{}.db", time.format(TIME)));
        if !path.exists() {
            return (path, second * 1000);
        }
        second += 1;
    }
}

fn parse(path: &Path) -> Option<Backup> {
    let rest = path.file_name()?.to_str()?.strip_suffix(".db")?.strip_prefix(NAME)?;
    let (before_restore, time) = match rest.strip_prefix(UNDO) {
        Some(time) => (true, time),
        None => (false, rest),
    };
    let at = DateTime::parse_from_str(time, TIME).ok()?.timestamp_millis();
    Some(Backup { path: path.to_owned(), at, before_restore })
}
