//! Đọc cả cây của một Linked folder.

use blitz_core::t;
use crate::browse::{Item, in_cloud, list, modified};
use crate::error::{Result, at_folder};
use blitz_core::fmt::number;
use blitz_core::wire::{DirInfo, FileInfo, FileKind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufReader, Seek};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_FILES: usize = 20_000;
const MAX_DIRS: usize = 5_000;
const MAX_DEPTH: usize = 16;
/// Đọc phần đầu ảnh chủ yếu là đợi ổ đĩa, nên chia cho vài luồng.
const READERS: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scan {
    /// Mọi thư mục con, `path` tính từ gốc và dùng dấu `/`. `dirs` và `files` đếm những gì nằm ngay trong đó.
    pub dirs: Vec<DirInfo>,
    /// Mọi file, mới sửa trước.
    pub files: Vec<FileInfo>,
    /// Tên các thư mục đã bỏ qua vì ẩn hoặc do máy tự sinh, như `target`.
    pub skipped: Vec<String>,
    /// Số mục không đọc được.
    pub unread: u32,
    /// Câu nói rõ vì sao danh sách này chưa đủ. `None` là đã đọc hết.
    pub cut: Option<String>,
}

/// Đọc cả cây con của `root`. Đưa lần đọc trước vào `before` thì những ảnh chưa đổi khỏi phải mở lại.
///
/// Thư mục không còn ở đó là lỗi [`crate::Error::NoFolder`], không phải danh sách trống.
pub fn scan(root: &Path, before: Option<&Scan>) -> Result<Scan> {
    let mut out = Scan::default();
    let mut skipped = BTreeSet::new();
    let mut photos: Vec<(usize, PathBuf)> = Vec::new();
    let known: HashMap<&str, &FileInfo> =
        before.into_iter().flat_map(|s| &s.files).map(|f| (f.path.as_str(), f)).collect();

    // Đi theo từng tầng, để khi phải dừng thì phần thiếu là phần nằm sâu nhất.
    let mut queue = VecDeque::from([(root.to_owned(), String::new(), 0, None::<usize>)]);
    'tree: while let Some((dir, prefix, depth, me)) = queue.pop_front() {
        let listing = match (list(&dir, MAX_FILES + 1), me) {
            (Ok(listing), _) => listing,
            (Err(e), None) => return Err(at_folder(root)(e)),
            (Err(_), Some(_)) => {
                out.unread += 1;
                continue;
            }
        };
        skipped.extend(listing.skipped);
        out.unread += listing.unread;
        if let Some(me) = me {
            let dirs = listing.items.iter().filter(|i| i.meta.is_dir()).count() as u32;
            let info = &mut out.dirs[me];
            (info.deep, info.dirs, info.files) = (dirs > 0, dirs, listing.items.len() as u32 - dirs);
        }
        for Item { name, path, meta } in listing.items {
            let rel = format!("{prefix}{name}");
            if meta.is_dir() {
                if depth == MAX_DEPTH || out.dirs.len() == MAX_DIRS {
                    out.cut = Some(t!("Thư mục này có quá nhiều thư mục con, nên những gì nằm sâu nhất không hiện ở đây.").into());
                    continue;
                }
                queue.push_back((path, format!("{rel}/"), depth + 1, Some(out.dirs.len())));
                out.dirs.push(DirInfo { path: rel, name, modified: modified(&meta), deep: false, dirs: 0, files: 0 });
                continue;
            }
            if out.files.len() == MAX_FILES {
                let most = number(MAX_FILES as i64);
                out.cut = Some(t!("Thư mục này có hơn {most} file, ở đây chỉ hiện {most} file.", most));
                break 'tree;
            }
            let (ext, kind) = kind_of(&name);
            let mut file =
                FileInfo { path: rel, name, ext, kind, bytes: meta.len(), modified: modified(&meta), size: None };
            if kind == FileKind::Image {
                match known.get(file.path.as_str()) {
                    Some(f) if f.size.is_some() && (f.modified, f.bytes) == (file.modified, file.bytes) => {
                        file.size = f.size;
                    }
                    _ if in_cloud(&meta) => {}
                    _ => photos.push((out.files.len(), path)),
                }
            }
            out.files.push(file);
        }
    }

    for (at, size) in measure(&photos) {
        out.files[at].size = Some(size);
    }
    out.files.sort_by(|a, b| (b.modified, &a.path).cmp(&(a.modified, &b.path)));
    out.dirs.sort_by(|a, b| a.path.cmp(&b.path));
    out.skipped = skipped.into_iter().collect();
    Ok(out)
}

/// Kích thước của từng ảnh. Ảnh hỏng hoặc đang bị khóa thì vắng mặt.
fn measure(photos: &[(usize, PathBuf)]) -> Vec<(usize, (u32, u32))> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut out = Vec::new();
        while let Some((at, path)) = photos.get(next.fetch_add(1, Ordering::Relaxed)) {
            out.extend(size_of(path).map(|size| (*at, size)));
        }
        out
    };
    std::thread::scope(|s| {
        let others: Vec<_> = (1..READERS.min(photos.len())).map(|_| s.spawn(work)).collect();
        let mut out = work();
        out.extend(others.into_iter().filter_map(|t| t.join().ok()).flatten());
        out
    })
}

/// Chỉ đọc phần đầu file. Ảnh chụp dọc bằng điện thoại thường lưu nằm ngang kèm dấu "xoay 90 độ", nên phải đọc
/// cả dấu đó.
fn size_of(path: &Path) -> Option<(u32, u32)> {
    let mut file = BufReader::new(File::open(path).ok()?);
    let size = imagesize::reader_size(&mut file).ok()?;
    let size = (u32::try_from(size.width).ok()?, u32::try_from(size.height).ok()?);
    file.rewind().ok()?;
    let turned = exif::Reader::new()
        .read_from_container(&mut file)
        .ok()
        .and_then(|e| e.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?.value.get_uint(0))
        .is_some_and(|n| (5..=8).contains(&n));
    Some(if turned { (size.1, size.0) } else { size })
}

/// Đuôi file viết hoa, và loại file. Chỉ xếp vào `Image`, `Video`, `Audio` những gì xem được ngay trong app.
fn kind_of(name: &str) -> (String, FileKind) {
    let ext = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains(' ') => ext.to_uppercase(),
        _ => String::new(),
    };
    let kind = match ext.as_str() {
        "PNG" | "JPG" | "JPEG" | "JFIF" | "WEBP" | "GIF" | "BMP" | "SVG" | "AVIF" | "ICO" => FileKind::Image,
        "MP4" | "M4V" | "WEBM" | "MOV" => FileKind::Video,
        "MP3" | "M4A" | "WAV" | "OGG" | "OPUS" | "FLAC" | "AAC" => FileKind::Audio,
        "PDF" => FileKind::Pdf,
        "MD" | "MARKDOWN" | "TXT" | "LOG" | "CSV" | "TSV" | "JSON" | "TOML" | "YAML" | "YML" | "XML" | "INI" | "SRT"
        | "TEX" | "HTML" | "CSS" | "SCSS" | "JS" | "JSX" | "TS" | "TSX" | "VUE" | "SVELTE" | "RS" | "PY" | "GO" | "C"
        | "H" | "CPP" | "HPP" | "CS" | "JAVA" | "KT" | "SWIFT" | "PHP" | "RB" | "LUA" | "SQL" | "SH" | "BAT" | "PS1" => {
            FileKind::Text
        }
        _ => FileKind::Other,
    };
    (ext, kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::testing::{Dir, link_dir};
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = Vec::new();
        image::RgbImage::new(w, h).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    fn paths(s: &Scan) -> Vec<&str> {
        s.files.iter().map(|f| f.path.as_str()).collect()
    }

    #[test]
    fn a_whole_tree_is_listed_newest_first() {
        let dir = Dir::new();
        dir.write("Ghi chú.md", b"# xin");
        dir.write("ảnh/bản in/Bìa sách.PNG", &png(30, 20));
        dir.write("ảnh/hỏng.jpg", b"khong phai anh");
        dir.write("target/debug/app.exe", b"x");
        dir.write("mã/node_modules/a/b.js", b"x");
        dir.write("mã/.git/HEAD", b"x");
        dir.write("không đuôi", b"");
        link_dir(&dir.path("lối tắt"), &dir.path("ảnh"));
        let now = SystemTime::now();
        for (n, f) in ["ảnh/bản in/Bìa sách.PNG", "Ghi chú.md", "ảnh/hỏng.jpg", "không đuôi"].iter().enumerate() {
            let file = fs::File::options().write(true).open(dir.path(f)).unwrap();
            file.set_modified(now - Duration::from_secs(60 * n as u64)).unwrap();
        }

        let s = scan(&dir.path(""), None).unwrap();
        assert_eq!(paths(&s), ["ảnh/bản in/Bìa sách.PNG", "Ghi chú.md", "ảnh/hỏng.jpg", "không đuôi"]);
        let f = &s.files[0];
        assert_eq!((f.name.as_str(), f.ext.as_str(), f.kind, f.size), ("Bìa sách.PNG", "PNG", FileKind::Image, Some((30, 20))));
        assert_eq!((s.files[2].size, s.files[1].kind, s.files[3].ext.as_str()), (None, FileKind::Text, ""));
        assert_eq!(s.files[1].bytes, 5);
        let dirs: Vec<_> = s.dirs.iter().map(|d| (d.path.as_str(), d.dirs, d.files)).collect();
        assert_eq!(dirs, [("mã", 0, 0), ("ảnh", 1, 1), ("ảnh/bản in", 0, 1)]);
        assert_eq!(s.skipped, [".git", "lối tắt", "node_modules", "target"]);
        assert_eq!((s.unread, s.cut), (0, None));
    }

    #[test]
    fn a_missing_folder_is_an_error_and_an_empty_one_is_not() {
        let dir = Dir::new();
        assert!(matches!(scan(&dir.path("đã rút"), None), Err(Error::NoFolder(_))));
        assert_eq!(scan(&dir.path(""), None).unwrap(), Scan::default());
    }

    #[cfg(windows)]
    #[test]
    fn locked_files_and_very_long_names_do_not_break_the_scan() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = Dir::new();
        dir.write("a.txt", b"x");
        let locked = dir.write("khóa.png", &png(4, 4));
        let _hold = fs::File::options().read(true).share_mode(0).open(&locked).unwrap();
        let deep = ["ngăn rất dài ".repeat(8).trim(), &"x".repeat(200), &"y".repeat(150)].join("/");
        let long = format!("{deep}/{}.png", "ế".repeat(200));
        dir.write(&long, &png(5, 6));

        let s = scan(&dir.path(""), None).unwrap();
        assert_eq!(s.files.len(), 3);
        let find = |p: &str| s.files.iter().find(|f| f.path == p).unwrap();
        assert_eq!(find("khóa.png").size, None);
        assert_eq!(find(&long).size, Some((5, 6)));
        assert!(crate::resolve(&dir.path(""), &long).is_ok());
    }

    #[test]
    fn a_portrait_photo_is_measured_the_way_it_is_shown() {
        let dir = Dir::new();
        dir.write("a.jpg", &crate::image::turned_jpeg(40, 30));
        assert_eq!(scan(&dir.path(""), None).unwrap().files[0].size, Some((30, 40)));
    }

    #[test]
    fn unchanged_photos_are_not_opened_again() {
        let dir = Dir::new();
        dir.write("a.png", &png(4, 4));
        dir.write("b.png", &png(6, 6));
        let mut before = scan(&dir.path(""), None).unwrap();
        for f in &mut before.files {
            f.size = Some((1, 1));
        }
        dir.write("b.png", &png(8, 9));
        let now = scan(&dir.path(""), Some(&before)).unwrap();
        let size = |p: &str| now.files.iter().find(|f| f.path == p).unwrap().size;
        assert_eq!((size("a.png"), size("b.png")), (Some((1, 1)), Some((8, 9))));
    }

    #[test]
    fn very_deep_trees_are_cut_and_say_so() {
        let dir = Dir::new();
        dir.write(&format!("{}cuối.txt", "d/".repeat(MAX_DEPTH + 2)), b"x");
        dir.write("đầu.txt", b"x");
        let s = scan(&dir.path(""), None).unwrap();
        assert_eq!(paths(&s), ["đầu.txt"]);
        assert_eq!(s.dirs.len(), MAX_DEPTH);
        assert!(s.cut.is_some());
    }
}
