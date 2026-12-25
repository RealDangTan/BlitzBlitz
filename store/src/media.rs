//! Kho ảnh và file người dùng đưa vào app. Tên file là băm của nội dung, nên một file không bao giờ đổi:
//! trùng thì khỏi ghi lại, và các bản sao lưu dùng chung được.

use crate::error::{Result, at};
use crate::Store;
use blitz_core::Data;
use blitz_core::model::Id;
use blitz_core::time::{DAY_MS, Millis};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) const ORPHANS: &str = "media.orphans";
/// File không còn ai dùng vẫn được giữ chừng này, để hoàn tác một lần xóa thì ảnh vẫn còn.
const KEEP_DAYS: i64 = 30;

impl Store {
    /// Cất một file và trả về id của nó. `ext` là đuôi file, có thể trống.
    pub fn media_put(&self, bytes: &[u8], ext: &str) -> Result<Id> {
        let id: Id = Sha256::digest(bytes)[..16].iter().map(|b| format!("{b:02x}")).collect();
        let root = self.media_dir();
        if find(&root, &id).is_some_and(|p| p.metadata().is_ok_and(|m| m.len() == bytes.len() as u64)) {
            return Ok(id);
        }
        let ext: String = ext.chars().filter(char::is_ascii_alphanumeric).take(8).collect();
        let name = if ext.is_empty() { id.clone() } else { format!("{id}.{}", ext.to_lowercase()) };
        let path = root.join(&id[..2]).join(name);
        settle(&path, |tmp| {
            let mut file = File::create(tmp)?;
            file.write_all(bytes)?;
            file.sync_all()
        })?;
        Ok(id)
    }

    /// Chỗ của file trên máy. `None` là máy này chưa có file đó, ví dụ chưa đồng bộ xong.
    pub fn media_path(&self, id: &str) -> Option<PathBuf> {
        find(&self.media_dir(), id)
    }

    pub fn media_get(&self, id: &str) -> Result<Option<Vec<u8>>> {
        self.media_path(id).map(|p| fs::read(&p).map_err(at(&p))).transpose()
    }

    /// Xóa những file mà 30 ngày nay không bản ghi `Media` nào dùng. Trả về số file đã xóa.
    pub fn media_sweep(&self, data: &Data, now: Millis) -> Result<usize> {
        let before: BTreeMap<Id, Millis> = self.get(ORPHANS)?.unwrap_or_default();
        let mut orphans = BTreeMap::new();
        let mut gone = 0;
        for (id, path) in files(&self.media_dir())? {
            if data.media.contains_key(&id) {
                continue;
            }
            let since = before.get(&id).copied().unwrap_or(now);
            if now - since > KEEP_DAYS * DAY_MS && fs::remove_file(&path).is_ok() {
                gone += 1;
            } else {
                orphans.insert(id, since);
            }
        }
        if orphans != before {
            self.set(ORPHANS, &orphans)?;
        }
        Ok(gone)
    }

    pub(crate) fn media_dir(&self) -> PathBuf {
        self.dir.join("media")
    }
}

/// Ghi vào một file tạm rồi đổi tên, để mất điện giữa chừng không để lại file dở dang mang tên thật.
pub(crate) fn settle(path: &Path, fill: impl FnOnce(&Path) -> io::Result<()>) -> Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(at(dir))?;
    let tmp = longer(path, ".part");
    fill(&tmp).and_then(|()| fs::rename(&tmp, path)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        at(path)(e)
    })
}

/// Nối thêm vào cuối tên file.
pub(crate) fn longer(path: &Path, tail: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(tail);
    name.into()
}

/// Id lấy từ ghi chú hoặc từ máy khác, nên phải đúng dạng băm mới được ghép vào đường dẫn.
pub(crate) fn find(root: &Path, id: &str) -> Option<PathBuf> {
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    fs::read_dir(root.join(&id[..2])).ok()?.flatten().map(|e| e.path()).find(|p| id_of(p).as_deref() == Some(id))
}

/// Mọi file trong một kho ảnh. Kho chưa có thì trống.
pub(crate) fn files(root: &Path) -> Result<Vec<(Id, PathBuf)>> {
    let mut out = Vec::new();
    let shards = match fs::read_dir(root) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(out),
        r => r.map_err(at(root))?,
    };
    for shard in shards.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        for file in fs::read_dir(&shard).map_err(at(&shard))? {
            let path = file.map_err(at(&shard))?.path();
            if let Some(id) = id_of(&path) {
                out.push((id, path));
            }
        }
    }
    Ok(out)
}

/// Chép những file mà `to` chưa có. `want` chọn file nào cần chép.
pub(crate) fn copy_missing(from: &Path, to: &Path, want: impl Fn(&str) -> bool) -> Result<()> {
    for (id, path) in files(from)? {
        let (Some(name), true) = (path.file_name(), want(&id)) else { continue };
        let size = path.metadata().map_err(at(&path))?.len();
        let dest = to.join(&id[..2]).join(name);
        if dest.metadata().is_ok_and(|m| m.len() == size) {
            continue;
        }
        settle(&dest, |tmp| fs::copy(&path, tmp).map(drop))?;
    }
    Ok(())
}

fn id_of(path: &Path) -> Option<Id> {
    let name = path.file_name()?.to_str()?;
    let id = name.split('.').next()?;
    (id.len() == 32 && !name.ends_with(".part")).then(|| id.to_owned())
}
