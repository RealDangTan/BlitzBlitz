//! SQLite trên máy: dữ liệu, nhật ký thay đổi, cài đặt riêng của máy, kho ảnh và sao lưu.
//!
//! [`Store`] giữ một kết nối duy nhất; bên gọi bọc nó trong Mutex cùng với `Ledger`. Riêng [`backup`] tự mở
//! kết nối của nó, nên sao lưu cả kho ảnh lớn mà không làm app đứng.

mod backup;
mod error;
mod media;

pub use backup::{Backup, backup, backups, set_aside};
pub use error::{Error, Result};

use blitz_core::Kind;
use blitz_core::ledger::{Change, Commit, Stamp, Stored};
use blitz_core::model::Id;
use blitz_core::time::{DAY_MS, Millis};
use error::at;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

const FILE: &str = "blitz.db";
/// Ghi vào đầu file SQLite, để không mở nhầm dữ liệu của app khác.
const APP_ID: i32 = 0x424c_545a;
/// Nhật ký cũ hơn chừng này thì dọn.
const LOG_DAYS: i64 = 60;

const DEVICE: &str = "device";
const SEQ: &str = "sync.seq";

/// Mỗi mục là một lần nâng cấp bảng. Chỉ thêm vào cuối, không sửa mục cũ.
const UPGRADES: &[&str] = &["
    CREATE TABLE cells(
        kind TEXT NOT NULL, id TEXT NOT NULL, field TEXT NOT NULL,
        value TEXT NOT NULL, stamp TEXT NOT NULL,
        PRIMARY KEY(kind, id, field)
    ) WITHOUT ROWID;
    CREATE TABLE log(
        n INTEGER PRIMARY KEY, at TEXT NOT NULL, kind TEXT NOT NULL, id TEXT NOT NULL, field TEXT NOT NULL,
        value TEXT NOT NULL, prev TEXT NOT NULL, batch TEXT NOT NULL, sent INTEGER NOT NULL
    );
    CREATE INDEX log_batch ON log(batch);
    CREATE INDEX log_unsent ON log(at) WHERE sent = 0;
    CREATE TABLE kv(key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
"];

pub struct Store {
    db: Connection,
    dir: PathBuf,
    device: String,
}

impl Store {
    /// Mở dữ liệu trong `dir`, tạo mới nếu chưa có. File hỏng thì trả lỗi và giữ nguyên file đó.
    pub fn open(dir: &Path) -> Result<Store> {
        std::fs::create_dir_all(dir).map_err(at(dir))?;
        let mut db = Connection::open(dir.join(FILE))?;
        db.busy_timeout(Duration::from_secs(5))?;
        // Kiểm trước khi đổi bất cứ thứ gì trong file.
        inspect(&db, "quick_check")?;
        db.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        upgrade(&mut db)?;

        let mut store = Store { db, dir: dir.to_owned(), device: String::new() };
        store.device = match store.get(DEVICE)? {
            Some(id) => id,
            None => {
                let id = random_id()?;
                store.set(DEVICE, &id)?;
                id
            }
        };
        Ok(store)
    }

    /// Thư mục chứa dữ liệu, để đưa cho [`backup`].
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Id của máy này, tạo một lần và không bao giờ đổi, kể cả khi lấy lại bản sao lưu của máy khác.
    pub fn device_id(&self) -> &str {
        &self.device
    }

    pub fn load(&self) -> Result<Vec<Stored>> {
        cells(&self.db)
    }

    /// Cất một thao tác của máy này: các ô đã đổi và nhật ký để gửi đi, cùng vào hoặc cùng không.
    pub fn save(&mut self, commit: &Commit) -> Result<()> {
        if commit.changes.is_empty() {
            return Ok(());
        }
        let tx = self.db.transaction()?;
        write(&tx, &commit.changes, false)?;
        Ok(tx.commit()?)
    }

    /// Cất những gì nhận từ máy khác, cùng vị trí đã đọc tới trên server. Không vào hộp gửi đi.
    pub fn receive(&mut self, commit: &Commit, seq: i64) -> Result<()> {
        let tx = self.db.transaction()?;
        write(&tx, &commit.changes, true)?;
        put(&tx, SEQ, &seq)?;
        Ok(tx.commit()?)
    }

    /// Đã đọc tới đâu trên server. Chưa đọc gì thì là 0.
    pub fn seq(&self) -> Result<i64> {
        Ok(self.get(SEQ)?.unwrap_or(0))
    }

    /// Đặt về 0 khi ghép sang một server khác.
    pub fn set_seq(&self, seq: i64) -> Result<()> {
        self.set(SEQ, &seq)
    }

    /// Các thay đổi của một thao tác, để hoàn tác. Trống khi nhật ký đã được dọn.
    pub fn batch(&self, id: &str) -> Result<Vec<Change>> {
        self.changes("SELECT at, kind, id, field, value, prev, batch FROM log WHERE batch = ?1 ORDER BY n", id)
    }

    /// Các thay đổi chưa gửi, cũ trước.
    pub fn outbox(&self, limit: usize) -> Result<Vec<Change>> {
        self.changes(
            "SELECT at, kind, id, field, value, prev, batch FROM log WHERE sent = 0 ORDER BY at LIMIT ?1",
            limit as i64,
        )
    }

    pub fn mark_sent(&mut self, sent: &[Stamp]) -> Result<()> {
        let tx = self.db.transaction()?;
        {
            let mut mark = tx.prepare_cached("UPDATE log SET sent = 1 WHERE sent = 0 AND at = ?1")?;
            for stamp in sent {
                mark.execute([stamp])?;
            }
        }
        Ok(tx.commit()?)
    }

    /// Đổi dấu của một ô mà không phải là sửa nó; `None` thì bỏ ô đó. Những lần sửa ô đó còn chờ gửi thì không gửi nữa.
    pub fn restamp(&mut self, kind: Kind, id: &str, field: &str, stamp: Option<&str>) -> Result<()> {
        let kind = kind.as_str();
        let tx = self.db.transaction()?;
        match stamp {
            Some(at) => tx.execute("UPDATE cells SET stamp = ?4 WHERE kind = ?1 AND id = ?2 AND field = ?3", params![kind, id, field, at])?,
            None => tx.execute("DELETE FROM cells WHERE kind = ?1 AND id = ?2 AND field = ?3", params![kind, id, field])?,
        };
        tx.execute("UPDATE log SET sent = 1 WHERE sent = 0 AND kind = ?1 AND id = ?2 AND field = ?3", params![kind, id, field])?;
        Ok(tx.commit()?)
    }

    /// Dùng ngay sau khi đã gửi trọn `Ledger::all_stored` lúc ghép lần đầu: nhật ký cũ đã nằm trong đó rồi.
    pub fn mark_all_sent(&self) -> Result<()> {
        self.db.execute("UPDATE log SET sent = 1 WHERE sent = 0", [])?;
        Ok(())
    }

    /// Dọn nhật ký cũ hơn 60 ngày. Khi máy đang ghép (`paired`) thì phần chưa gửi được giữ lại.
    pub fn trim_log(&self, now: Millis, paired: bool) -> Result<usize> {
        let before = format!("{:013}", now - LOG_DAYS * DAY_MS);
        Ok(self.db.execute("DELETE FROM log WHERE at < ?1 AND (sent = 1 OR NOT ?2)", params![before, paired])?)
    }

    /// Đọc một cài đặt riêng của máy. Giá trị không còn đọc được thì coi như chưa đặt.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let text: Option<String> =
            self.db.prepare_cached("SELECT value FROM kv WHERE key = ?1")?.query_row([key], |r| r.get(0)).optional()?;
        Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
    }

    /// Cài đặt có tên bắt đầu bằng `sync` không quay lại khi lấy lại bản sao lưu, để máy đã bỏ ghép không tự
    /// ghép lại.
    pub fn set<T: Serialize + ?Sized>(&self, key: &str, value: &T) -> Result<()> {
        put(&self.db, key, value)
    }

    pub fn remove(&self, key: &str) -> Result<()> {
        self.db.execute("DELETE FROM kv WHERE key = ?1", [key])?;
        Ok(())
    }

    fn changes(&self, sql: &str, param: impl rusqlite::ToSql) -> Result<Vec<Change>> {
        let mut query = self.db.prepare_cached(sql)?;
        let rows = query.query_map([param], change)?;
        // Dòng không đọc được thì bỏ qua, để một dòng lỗi không chặn cả hàng đợi gửi đi.
        rows.filter_map(|r| r.transpose()).map(|r| r.map_err(Error::from)).collect()
    }
}

/// Kiểm một file SQLite mà không sửa nó. Trả về số phiên bản bảng; 0 là file mới tinh.
fn inspect(db: &Connection, check: &str) -> Result<usize> {
    let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let app: i32 = db.pragma_query_value(None, "application_id", |r| r.get(0))?;
    let tables: i64 = db.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0))?;
    if (version, app, tables) == (0, 0, 0) {
        return Ok(0);
    }
    if app != APP_ID {
        return Err(Error::Broken);
    }
    let said: String = db.pragma_query_value(None, check, |r| r.get(0))?;
    if said != "ok" {
        return Err(Error::Broken);
    }
    let version = usize::try_from(version).map_err(|_| Error::Broken)?;
    if version > UPGRADES.len() { Err(Error::Newer) } else { Ok(version) }
}

fn upgrade(db: &mut Connection) -> Result<()> {
    let have: usize = db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?.unsigned_abs() as usize;
    for (n, sql) in UPGRADES.iter().enumerate().skip(have) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "application_id", APP_ID)?;
        tx.pragma_update(None, "user_version", n as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

fn cells(db: &Connection) -> Result<Vec<Stored>> {
    let mut query = db.prepare("SELECT kind, id, field, value, stamp FROM cells ORDER BY kind, id")?;
    let mut rows = query.query([])?;
    let mut out: Vec<Stored> = Vec::new();
    while let Some(r) = rows.next()? {
        let (kind, id): (String, String) = (r.get(0)?, r.get(1)?);
        // Ô không đọc được thì về mặc định, như `Data::set`, thay vì làm cả app không mở được.
        let (Some(kind), Some(value)) = (Kind::parse(&kind), json(r, 3)?) else { continue };
        if out.last().is_none_or(|s| s.kind != kind || s.id != id) {
            out.push(Stored { kind, id, fields: Default::default(), stamps: Default::default() });
        }
        if let Some(s) = out.last_mut() {
            let field: String = r.get(2)?;
            s.stamps.insert(field.clone(), r.get(4)?);
            s.fields.insert(field, value);
        }
    }
    Ok(out)
}

fn write(tx: &Transaction, changes: &[Change], sent: bool) -> Result<()> {
    let mut cell = tx.prepare_cached(
        "INSERT INTO cells(kind, id, field, value, stamp) VALUES(?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(kind, id, field) DO UPDATE SET value = excluded.value, stamp = excluded.stamp
         WHERE excluded.stamp > stamp",
    )?;
    let mut log = tx.prepare_cached(
        "INSERT INTO log(at, kind, id, field, value, prev, batch, sent) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    for c in changes {
        let (kind, value, prev) = (c.kind.as_str(), c.value.to_string(), c.prev.to_string());
        cell.execute(params![kind, c.id, c.field, value, c.at])?;
        log.execute(params![c.at, kind, c.id, c.field, value, prev, c.batch, sent])?;
    }
    Ok(())
}

fn put<T: Serialize + ?Sized>(db: &Connection, key: &str, value: &T) -> Result<()> {
    let text = serde_json::to_string(value).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;
    db.prepare_cached("INSERT INTO kv(key, value) VALUES(?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value")?
        .execute(params![key, text])?;
    Ok(())
}

fn change(r: &Row) -> rusqlite::Result<Option<Change>> {
    let (Some(kind), Some(value), Some(prev)) = (Kind::parse(&r.get::<_, String>(1)?), json(r, 4)?, json(r, 5)?) else {
        return Ok(None);
    };
    Ok(Some(Change { at: r.get(0)?, kind, id: r.get(2)?, field: r.get(3)?, value, prev, batch: r.get(6)? }))
}

fn json(r: &Row, column: usize) -> rusqlite::Result<Option<Value>> {
    Ok(serde_json::from_str(r.get_ref(column)?.as_str()?).ok())
}

/// 12 chữ số và chữ thường, đủ để không máy nào trùng máy nào.
fn random_id() -> Result<Id> {
    const LETTERS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
    let mut bytes = [0u8; 12];
    getrandom::fill(&mut bytes).map_err(Error::Random)?;
    Ok(bytes.iter().map(|b| LETTERS[(b % 32) as usize] as char).collect())
}

#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
