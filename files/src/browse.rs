//! Duyệt thư mục trên máy, để người dùng chọn một thư mục làm Linked folder.

use blitz_core::t;
use crate::error::{Result, at_folder};
use blitz_core::fmt::fold;
use blitz_core::time::Millis;
use blitz_core::wire::{DirInfo, Root};
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Đếm tới chừng này là đủ để người dùng nhận ra thư mục.
const COUNT: usize = 10_000;

/// Một mục mà người dùng nên thấy.
pub(crate) struct Item {
    pub name: String,
    pub path: PathBuf,
    pub meta: Metadata,
}

pub(crate) struct Listing {
    pub items: Vec<Item>,
    /// Tên các thư mục đã bỏ qua vì ẩn hoặc do máy tự sinh.
    pub skipped: Vec<String>,
    /// Số mục Windows không cho đọc, hoặc tên không đọc được thành chữ.
    pub unread: u32,
}

/// Những gì nằm ngay trong một thư mục, tối đa `max` mục.
pub(crate) fn list(dir: &Path, max: usize) -> io::Result<Listing> {
    let mut out = Listing { items: Vec::new(), skipped: Vec::new(), unread: 0 };
    for entry in fs::read_dir(dir)? {
        if out.items.len() >= max {
            break;
        }
        // Lấy từ chính danh sách của thư mục, không mở từng file, nên file đang bị khóa vẫn hiện ra.
        let Ok((entry, meta)) = entry.and_then(|e| e.metadata().map(|m| (e, m))) else {
            out.unread += 1;
            continue;
        };
        let Ok(name) = entry.file_name().into_string() else {
            out.unread += 1;
            continue;
        };
        // Liên kết có thể trỏ ra ngoài hoặc trỏ vòng lại chính nó.
        let link = meta.file_type().is_symlink();
        if link || is_hidden(&name, &meta) || (meta.is_dir() && is_generated(&name)) {
            if meta.is_dir() || link {
                out.skipped.push(name);
            }
            continue;
        }
        out.items.push(Item { path: entry.path(), name, meta });
    }
    Ok(out)
}

/// Thư mục máy tự sinh, dựng lại được, thường có hàng chục nghìn file (ADR 0004).
pub(crate) fn is_generated(name: &str) -> bool {
    name.starts_with('.') || ["node_modules", "target", "__pycache__", "venv"].iter().any(|g| name.eq_ignore_ascii_case(g))
}

fn is_hidden(name: &str, meta: &Metadata) -> bool {
    name.starts_with('.') || attributes(meta) & (0x2 | 0x4) != 0
}

/// File chỉ có tên trên máy, nội dung còn ở OneDrive hoặc tương tự. Đọc nó là bắt máy tải về.
pub(crate) fn in_cloud(meta: &Metadata) -> bool {
    attributes(meta) & (0x1000 | 0x40_0000) != 0
}

#[cfg(windows)]
fn attributes(meta: &Metadata) -> u32 {
    std::os::windows::fs::MetadataExt::file_attributes(meta)
}

#[cfg(not(windows))]
fn attributes(_: &Metadata) -> u32 {
    0
}

pub(crate) fn modified(meta: &Metadata) -> Millis {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as Millis)
}

/// Các thư mục con của một thư mục, xếp theo tên. Mục nào Windows không cho đọc thì bỏ qua.
pub fn dirs(path: &Path) -> Result<Vec<DirInfo>> {
    let mut out: Vec<DirInfo> = list(path, usize::MAX)
        .map_err(at_folder(path))?
        .items
        .into_iter()
        .filter(|i| i.meta.is_dir())
        .filter_map(|i| {
            let inside = list(&i.path, COUNT).ok()?;
            let dirs = inside.items.iter().filter(|x| x.meta.is_dir()).count() as u32;
            Some(DirInfo {
                path: i.path.to_str()?.to_owned(),
                name: i.name,
                modified: modified(&i.meta),
                deep: dirs > 0,
                dirs,
                files: inside.items.len() as u32 - dirs,
            })
        })
        .collect();
    out.sort_by_cached_key(|d| (fold(&d.name), d.name.clone()));
    Ok(out)
}

/// Nơi bắt đầu tìm: các ổ đĩa, rồi những thư mục quen thuộc của người dùng.
pub fn roots() -> Vec<Root> {
    let known = [
        (::dirs::desktop_dir(), "Desktop", "monitor"),
        (::dirs::document_dir(), "Documents", "folder"),
        (::dirs::picture_dir(), "Pictures", "image"),
        (::dirs::download_dir(), "Downloads", "download"),
    ];
    let known = known.into_iter().filter_map(|(path, name, icon)| {
        let path = path.filter(|p| p.is_dir())?.to_str()?.to_owned();
        Some(Root { path, name: name.into(), icon: icon.into() })
    });
    drives().into_iter().chain(known).collect()
}

/// Thư mục riêng của người dùng, rồi các ổ cắm thêm.
#[cfg(not(windows))]
fn drives() -> Vec<Root> {
    let user = std::env::var("USER").unwrap_or_default();
    let mounts = if cfg!(target_os = "macos") { vec!["/Volumes".into()] } else { vec![format!("/media/{user}"), format!("/run/media/{user}")] };
    let plugged = mounts.iter().filter_map(|dir| std::fs::read_dir(dir).ok()).flatten().flatten().map(|e| e.path());
    // Trong /Volumes, ổ của chính máy chỉ là một lối tắt về "/".
    let plugged = plugged.filter(|p| !p.is_symlink() && p.is_dir()).filter_map(|p| Some((p.file_name()?.to_str()?.to_owned(), p)));
    let home = ::dirs::home_dir().map(|p| (t!("Thư mục của tôi").to_owned(), p, "folder"));
    let plugged = plugged.map(|(name, p)| (name, p, "hard-drive"));
    let root = |(name, path, icon): (String, std::path::PathBuf, &str)| Some(Root { path: path.to_str()?.to_owned(), name, icon: icon.into() });
    home.into_iter().chain(plugged).filter_map(root).collect()
}

#[cfg(windows)]
fn drives() -> Vec<Root> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetThreadErrorMode};
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    const REMOTE: u32 = 4;

    let mut out = Vec::new();
    // SAFETY: mọi con trỏ đều trỏ vào vùng nhớ sống tới hết khối này, và độ dài đưa vào đúng với vùng nhớ đó.
    unsafe {
        // Không có dòng này thì đầu đọc thẻ đang trống làm Windows bật cửa sổ "There is no disk in the drive".
        let mut before = 0;
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut before);
        let mask = GetLogicalDrives();
        for letter in (b'A'..=b'Z').filter(|l| mask & (1 << (l - b'A')) != 0) {
            let wide = [letter as u16, b':' as u16, b'\\' as u16, 0];
            let kind = GetDriveTypeW(wide.as_ptr());
            let letter = letter as char;
            let name = match kind {
                // Hỏi tên một ổ mạng đang mất kết nối thì phải đợi rất lâu.
                REMOTE => t!("Ổ mạng ({letter}:)", letter),
                FIXED | REMOVABLE => {
                    let mut label = [0u16; 261];
                    let found = GetVolumeInformationW(
                        wide.as_ptr(),
                        label.as_mut_ptr(),
                        label.len() as u32,
                        null_mut(),
                        null_mut(),
                        null_mut(),
                        null_mut(),
                        0,
                    );
                    if found == 0 {
                        continue;
                    }
                    let end = label.iter().position(|c| *c == 0).unwrap_or(label.len());
                    match String::from_utf16_lossy(&label[..end]) {
                        label if label.is_empty() => t!("Ổ {letter}:", letter),
                        label => format!("{label} ({letter}:)"),
                    }
                }
                _ => continue,
            };
            out.push(Root { path: format!("{letter}:\\"), name, icon: "hard-drive".into() });
        }
        SetThreadErrorMode(before, null_mut());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::testing::{Dir, link_dir};

    #[test]
    fn choosing_a_folder_hides_what_the_user_did_not_make() {
        let dir = Dir::new();
        dir.write("Đồ án/a.png", b"x");
        dir.write("Đồ án/bản in/b.pdf", b"x");
        dir.write("Đồ án/node_modules/c.js", b"x");
        dir.write("Đồ án/.git/config", b"x");
        dir.write("chụp gốm/d.jpg", b"x");
        dir.write("target/debug/e", b"x");
        dir.write(".obsidian/app.json", b"x");
        dir.write("ghi chú.md", b"x");
        // macOS và Linux không có thuộc tính ẩn, chỉ có tên bắt đầu bằng dấu chấm như `.obsidian` ở trên.
        #[cfg(windows)]
        dir.write("ẩn/x", b"x");
        #[cfg(windows)]
        std::process::Command::new("attrib").arg("+h").arg(dir.path("ẩn")).status().unwrap();
        link_dir(&dir.path("vòng"), &dir.path(""));

        let got = dirs(&dir.path("")).unwrap();
        let names: Vec<_> = got.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["chụp gốm", "Đồ án"]);
        assert_eq!((got[1].dirs, got[1].files, got[1].deep), (1, 1, true));
        assert_eq!((got[0].dirs, got[0].files, got[0].deep), (0, 1, false));
        assert_eq!(got[1].path, dir.path("Đồ án").to_str().unwrap());
        assert!(matches!(dirs(&dir.path("mất")), Err(Error::NoFolder(_))));
    }

    #[cfg(windows)]
    #[test]
    fn the_places_to_start_from_exist() {
        let got = roots();
        assert!(got.iter().any(|r| r.icon == "hard-drive" && r.path == r"C:\"), "{got:?}");
        assert!(got.iter().all(|r| Path::new(&r.path).is_dir()), "{got:?}");
        dirs(Path::new(&got[0].path)).unwrap();
    }
}
