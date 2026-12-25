//! Ổ đĩa giả cho trang trưng bày: vài thư mục của bản vẽ, đọc bằng đúng các lệnh `roots`, `dirs`, `link`, `tree`,
//! `read_text`, `import` của app thật. Không có trong bản phát hành.
//!
//! File mẫu không có ảnh thật. Địa chỉ ảnh của nó là `look:{...}`, và màn hình tự vẽ hình đó.

use blitz_core::t;
use super::{Fake, field, json_of};
use blitz_core::Id;
use blitz_core::wire::{DirInfo, Event, FileInfo, FileKind, Oops, Root, TextFile, Tree};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;

struct Disk {
    roots: Vec<Root>,
    /// Thư mục trên máy, `path` là đường dẫn đầy đủ.
    dirs: Vec<DirInfo>,
    files: Vec<Sample>,
    /// Trong thư mục này app bỏ qua những thư mục nào.
    skipped: Vec<(String, Vec<String>)>,
}

struct Sample {
    /// Đường dẫn đầy đủ của thư mục chứa nó.
    dir: String,
    /// `path` là tên file trong thư mục đó.
    info: FileInfo,
    /// Hình của nó, là JSON.
    look: String,
    text: String,
    /// Ghi âm và video dài mấy giây.
    secs: u32,
    /// Địa chỉ `blob:` của file người dùng vừa kéo vào.
    url: String,
}

/// File đang được chép vào: Project, tên, và những khúc đã nhận.
type Copying = (Id, String, js_sys::Array);

thread_local! {
    static DISK: RefCell<Option<Disk>> = const { RefCell::new(None) };
    static COPYING: RefCell<BTreeMap<String, Copying>> = const { RefCell::new(BTreeMap::new()) };
}

/// Một file mẫu ngoài kho này: thư mục, thông tin, hình, chữ, và dài mấy giây.
pub type Row = (String, FileInfo, String, String, u32);

pub fn put(roots: Vec<Root>, dirs: Vec<DirInfo>, files: Vec<Row>, skipped: Vec<(String, Vec<String>)>) {
    let files = files.into_iter().map(|(dir, info, look, text, secs)| Sample { dir, info, look, text, secs, url: String::new() }).collect();
    DISK.set(Some(Disk { roots, dirs, files, skipped }));
}

fn slash(path: &str) -> char {
    if path.contains('\\') { '\\' } else { '/' }
}

/// `path` tính từ thư mục `of`. Trống khi là chính nó.
fn rel(path: &str, of: &str) -> Option<String> {
    let sep = slash(path);
    let rest = path.strip_prefix(of.trim_end_matches(sep))?;
    let rest = rest.trim_end_matches(sep);
    (rest.is_empty() || rest.starts_with(sep)).then(|| rest.trim_start_matches(sep).replace(sep, "/"))
}

fn lost(path: &str) -> Oops {
    Oops(t!("Không thấy thư mục {path}. Nếu nó nằm trên ổ cứng rời thì hãy cắm ổ vào.", path))
}

fn root_of(f: &Fake, project: &str) -> Result<String, Oops> {
    f.paths.get(project).cloned().ok_or_else(|| Oops(t!("Project này chưa có thư mục trên máy này.").into()))
}

impl Disk {
    fn has(&self, path: &str) -> bool {
        self.dirs.iter().any(|d| rel(&d.path, path).is_some()) || self.files.iter().any(|s| rel(&s.dir, path).is_some())
    }

    fn tree(&self, root: &str) -> Result<Tree, Oops> {
        if !self.has(root) {
            return Err(lost(root));
        }
        let mut dirs: BTreeMap<String, DirInfo> = BTreeMap::new();
        let mut files = vec![];
        for s in &self.files {
            let Some(at) = rel(&s.dir, root) else { continue };
            let mut path = String::new();
            for name in at.split('/').filter(|n| !n.is_empty()) {
                path = if path.is_empty() { name.into() } else { format!("{path}/{name}") };
                let new = || DirInfo { path: path.clone(), name: name.into(), modified: s.info.modified, deep: false, dirs: 0, files: 0 };
                dirs.entry(path.clone()).or_insert_with(new);
            }
            if let Some(d) = dirs.get_mut(&at) {
                d.files += 1;
            }
            let path = if at.is_empty() { s.info.path.clone() } else { format!("{at}/{}", s.info.path) };
            files.push(FileInfo { path, ..s.info.clone() });
        }
        files.sort_by_key(|x| std::cmp::Reverse(x.modified));
        let skipped = self.skipped.iter().find(|(path, _)| path == root).map(|s| s.1.clone()).unwrap_or_default();
        Ok(Tree { dirs: dirs.into_values().collect(), files, skipped, unread: 0, cut: None })
    }

    fn dirs(&self, path: &str) -> Vec<DirInfo> {
        let near = |d: &&DirInfo| rel(&d.path, path).is_some_and(|r| !r.is_empty() && !r.contains('/'));
        self.dirs.iter().filter(near).cloned().collect()
    }

    fn find(&self, root: &str, path: &str) -> Option<&Sample> {
        self.files.iter().find(|s| match rel(&s.dir, root) {
            Some(at) if at.is_empty() => s.info.path == path,
            Some(at) => path.strip_prefix(&at).and_then(|p| p.strip_prefix('/')) == Some(&s.info.path),
            None => false,
        })
    }
}

/// Trả lời một lệnh. `None` là lệnh không phải của ổ đĩa, hoặc trang này không có ổ đĩa.
pub(super) fn call(f: &mut Fake, command: &str, args: &Value) -> Option<Result<Value, Oops>> {
    DISK.with_borrow_mut(|disk| answer(f, disk.as_mut()?, command, args).transpose())
}

fn answer(f: &mut Fake, disk: &mut Disk, command: &str, args: &Value) -> Result<Option<Value>, Oops> {
    let project = || field::<Id>(args, "project");
    let path = || field::<String>(args, "path");
    let out = match command {
        "roots" => json_of(&disk.roots),
        "dirs" => {
            let path = path()?;
            if disk.has(&path) || disk.roots.iter().any(|r| r.path == path) { json_of(disk.dirs(&path)) } else { Err(lost(&path)) }
        }
        "link" => {
            let project = project()?;
            match field::<Option<String>>(args, "path")? {
                Some(path) if !disk.has(&path) => return Err(lost(&path)),
                Some(path) => f.paths.insert(project.clone(), path),
                None => f.paths.remove(&project),
            };
            tell(project);
            json_of(())
        }
        "tree" => json_of(disk.tree(&root_of(f, &project()?)?)?),
        "read_text" => {
            let (root, path) = (root_of(f, &project()?)?, path()?);
            let file = disk.find(&root, &path).ok_or_else(|| Oops(t!("Không thấy file {path}.", path)))?;
            json_of(TextFile { text: file.text.clone(), cut: false })
        }
        "open_file" | "reveal_file" => disk.tree(&root_of(f, &project()?)?).and_then(|_| json_of(())),
        "import_start" => {
            let ticket = f.ctx.id();
            let copying = (project()?, field::<String>(args, "name")?, js_sys::Array::new());
            COPYING.with_borrow_mut(|c| c.insert(ticket.clone(), copying));
            json_of(ticket)
        }
        "import_end" => {
            let ticket: String = field(args, "ticket")?;
            let copying = COPYING.with_borrow_mut(|c| c.remove(&ticket)).ok_or_else(|| Oops(t!("Không chép được file này.").into()))?;
            let root = root_of(f, &copying.0)?;
            let name = keep(disk, &root, copying.1, &copying.2, f.ctx.clock.now)?;
            tell(copying.0);
            json_of(name)
        }
        _ => return Ok(None),
    };
    out.map(Some)
}

/// Thêm file vào thư mục. Trùng tên thì thêm số, file cũ không bị ghi đè.
fn keep(disk: &mut Disk, root: &str, name: String, pieces: &js_sys::Array, now: i64) -> Result<String, Oops> {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((&name, ""));
    let dot = if ext.is_empty() { "" } else { "." };
    let taken = |n: &str| disk.files.iter().any(|s| s.dir == root && s.info.path == n);
    let free = (1..).map(|i| if i == 1 { name.clone() } else { format!("{stem} ({i}){dot}{ext}") }).find(|n| !taken(n)).unwrap_or_default();
    let blob = web_sys::Blob::new_with_u8_array_sequence(pieces).map_err(|_| Oops(t!("Không chép được {name}", name)))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| Oops(t!("Không chép được {name}", name)))?;
    let ext = ext.to_uppercase();
    let kind = match ext.as_str() {
        "PNG" | "JPG" | "JPEG" | "WEBP" | "GIF" | "SVG" => FileKind::Image,
        "MP4" | "WEBM" | "MOV" => FileKind::Video,
        "MP3" | "M4A" | "WAV" | "OGG" => FileKind::Audio,
        "PDF" => FileKind::Pdf,
        "MD" | "TXT" => FileKind::Text,
        _ => FileKind::Other,
    };
    let text = pieces.iter().map(|p| String::from_utf8_lossy(&js_sys::Uint8Array::from(p).to_vec()).into_owned()).collect::<String>();
    let info = FileInfo { path: free.clone(), name: free.clone(), ext, kind, bytes: blob.size() as u64, modified: now + disk.files.len() as i64, size: None };
    disk.files.push(Sample { dir: root.into(), info, look: String::new(), text: if kind == FileKind::Text { text } else { String::new() }, secs: 0, url });
    Ok(free)
}

/// Phần nền thật cũng báo tin này mỗi khi thư mục đổi.
fn tell(project: Id) {
    leptos::task::spawn_local(async move { super::say(Event::Folder(project)) });
}

pub(super) fn piece(ticket: &str, bytes: &[u8]) -> Option<Result<Value, Oops>> {
    COPYING.with_borrow(|c| {
        c.get(ticket)?.2.push(&js_sys::Uint8Array::from(bytes));
        Some(json_of(()))
    })
}

/// Địa chỉ của `thumb/<project>/<đường dẫn>` và `file/<project>/<đường dẫn>`.
pub(super) fn url(f: &Fake, path: &str) -> Option<String> {
    let (kind, rest) = path.split_once('/')?;
    let (project, path) = rest.split_once('/')?;
    let root = f.paths.get(project)?;
    DISK.with_borrow(|disk| {
        let file = disk.as_ref()?.find(root, path)?;
        Some(match kind {
            _ if !file.url.is_empty() => file.url.clone(),
            "thumb" => format!("look:{}", file.look),
            _ if file.secs > 0 => sound(file.secs),
            _ => String::new(),
        })
    })
}

/// Một đoạn tiếng ngân nhỏ dài đúng `secs` giây, để thử nút phát.
fn sound(secs: u32) -> String {
    const RATE: u32 = 4000;
    let size = secs * RATE;
    let mut wav: Vec<u8> = Vec::with_capacity(44 + size as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(RATE.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend([1, 0, 8, 0]);
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend((0..size).map(|i| (128.0 + 6.0 * (i as f64 * 0.35).sin()) as u8));
    let how = web_sys::BlobPropertyBag::new();
    how.set_type("audio/wav");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(wav.as_slice()));
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &how);
    blob.and_then(|b| web_sys::Url::create_object_url_with_blob(&b)).unwrap_or_default()
}
