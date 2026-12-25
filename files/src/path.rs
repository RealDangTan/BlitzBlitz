//! Từ đường dẫn tương đối ra file thật, đọc chữ, và chép file người dùng kéo vào.

use crate::error::{Error, Result, at, at_folder};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

/// Tìm file thật ứng với một đường dẫn tương đối trong Linked folder. Mọi thứ trỏ ra ngoài thư mục đó đều bị
/// chặn: `..`, đường dẫn tuyệt đối, tên ổ đĩa, và liên kết. `rel` trống là chính thư mục đó.
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf> {
    let home = fs::canonicalize(root).map_err(at_folder(root))?;
    let mut path = home.clone();
    if !rel.is_empty() {
        for part in rel.split(['/', '\\']) {
            // Dấu `:` là tên ổ đĩa hoặc luồng phụ của NTFS, không bao giờ nằm trong tên file.
            if matches!(part, "" | "." | "..") || part.contains([':', '\0']) {
                return Err(Error::Outside);
            }
            path.push(part);
        }
    }
    let real = fs::canonicalize(&path).map_err(at(&path))?;
    // So hai đường dẫn đã giải hết liên kết, ở cùng một dạng, trước khi đổi về dạng quen thuộc.
    if !real.starts_with(&home) {
        return Err(Error::Outside);
    }
    Ok(dunce::simplified(&real).to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Text {
    pub text: String,
    /// File dài hơn giới hạn nên đây chỉ là phần đầu.
    pub cut: bool,
}

/// Đọc một file chữ, tối đa `max` byte. Hiểu UTF-8 và UTF-16 có dấu đầu file. Xuống dòng luôn là `\n`.
pub fn read_text(root: &Path, rel: &str, max: usize) -> Result<Text> {
    let path = resolve(root, rel)?;
    let mut bytes = Vec::new();
    File::open(&path).and_then(|f| f.take(max as u64 + 1).read_to_end(&mut bytes)).map_err(at(&path))?;
    let cut = bytes.len() > max;
    bytes.truncate(max);
    let text = decode(&bytes, cut);
    if text.contains('\0') {
        return Err(Error::NotText);
    }
    Ok(Text { text: text.replace("\r\n", "\n"), cut })
}

fn decode(bytes: &[u8], cut: bool) -> String {
    let wide = |body: &[u8], read: fn([u8; 2]) -> u16| {
        let mut units: Vec<u16> = body.as_chunks().0.iter().map(|b| read(*b)).collect();
        if cut && units.last().is_some_and(|u| (0xd800..0xdc00).contains(u)) {
            units.pop();
        }
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, body @ ..] => wide(body, u16::from_le_bytes),
        [0xfe, 0xff, body @ ..] => wide(body, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, body @ ..] | body => match std::str::from_utf8(body) {
            // Chỗ cắt rơi vào giữa một chữ có dấu.
            Err(e) if cut && e.error_len().is_none() => String::from_utf8_lossy(&body[..e.valid_up_to()]).into(),
            _ => String::from_utf8_lossy(body).into(),
        },
    }
}

/// Chép một file người dùng kéo vào Linked folder và trả về đường dẫn tương đối của nó. Trùng tên thì thêm
/// ` (2)`, không bao giờ ghi đè. File vốn đã nằm trong thư mục thì để yên.
pub fn import(root: &Path, src: &Path) -> Result<String> {
    let home = fs::canonicalize(root).map_err(at_folder(root))?;
    let from = fs::canonicalize(src).map_err(at(src))?;
    let info = from.metadata().map_err(at(src))?;
    if !info.is_file() {
        return Err(Error::NotAFile);
    }
    if let Ok(inside) = from.strip_prefix(&home) {
        let parts: Vec<_> = inside.iter().map(|p| p.to_string_lossy()).collect();
        return Ok(parts.join("/"));
    }
    let (Some(stem), Some(name)) = (src.file_stem(), src.file_name()) else { return Err(Error::NotAFile) };
    let (stem, name) = (stem.to_string_lossy(), name.to_string_lossy());
    let ext = &name[stem.len()..];

    let mut input = File::open(&from).map_err(at(src))?;
    let mut n = 1;
    let (rel, path, mut output) = loop {
        let rel = if n == 1 { name.to_string() } else { format!("{stem} ({n}){ext}") };
        let path = home.join(&rel);
        // `create_new` thất bại khi tên đã có, kể cả khi một app khác vừa tạo file đó.
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => break (rel, path, file),
            Err(e) if e.kind() == ErrorKind::AlreadyExists || path.exists() => n += 1,
            Err(e) => return Err(at(root)(e)),
        }
    };
    let copied = io::copy(&mut input, &mut output).and_then(|_| {
        // Giữ ngày sửa của bản gốc như File Explorer. Có ổ đĩa không cho đặt, khi đó thì thôi.
        if let Ok(time) = info.modified() {
            let _ = output.set_modified(time);
        }
        output.sync_all()
    });
    drop(output);
    copied.map_err(|e| {
        // File này do chính hàm này vừa tạo, còn dở dang.
        let _ = fs::remove_file(&path);
        at(root)(e)
    })?;
    Ok(rel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Dir, link_dir};

    #[test]
    fn paths_that_leave_the_folder_are_refused() {
        let dir = Dir::new();
        dir.write("Dự án/ảnh/bìa.png", b"x");
        dir.write("bí mật.txt", b"x");
        let root = dir.path("Dự án");
        assert!(resolve(&root, "ảnh/bìa.png").unwrap().ends_with(r"Dự án\ảnh\bìa.png"));
        assert_eq!(resolve(&root, "").unwrap(), dunce::canonicalize(&root).unwrap());
        for bad in ["../bí mật.txt", r"..\bí mật.txt", "ảnh/../../bí mật.txt", "/Windows", r"C:\Windows", "C:Windows", "ảnh//bìa.png", "ảnh/bìa.png:x", r"\\máy\chung"] {
            assert!(matches!(resolve(&root, bad), Err(Error::Outside)), "{bad}");
        }
        assert!(!resolve(&root, ".. /bí mật.txt").is_ok_and(|p| p.ends_with("bí mật.txt")));
        assert!(matches!(resolve(&root, "không có.png"), Err(Error::NoFile(_))));
        assert!(matches!(resolve(&dir.path("đã rút"), "a.png"), Err(Error::NoFolder(_))));
    }

    #[test]
    fn a_link_pointing_outside_is_refused() {
        let dir = Dir::new();
        dir.write("ngoài/bí mật.txt", b"x");
        dir.write("Dự án/a.txt", b"x");
        let root = dir.path("Dự án");
        link_dir(&root.join("lối tắt"), &dir.path("ngoài"));
        assert!(matches!(resolve(&root, "lối tắt/bí mật.txt"), Err(Error::Outside)));
        assert!(matches!(read_text(&root, "lối tắt/bí mật.txt", 10), Err(Error::Outside)));
    }

    #[test]
    fn text_is_read_in_every_common_encoding() {
        let dir = Dir::new();
        let said = "Tiếng Việt 🍜\ndòng hai";
        let wide = |f: fn(u16) -> [u8; 2], bom: [u8; 2]| {
            bom.into_iter().chain(said.encode_utf16().flat_map(f)).collect::<Vec<u8>>()
        };
        dir.write("a.md", said.replace('\n', "\r\n").as_bytes());
        dir.write("b.md", format!("\u{feff}{said}").as_bytes());
        dir.write("c.md", &wide(u16::to_le_bytes, [0xff, 0xfe]));
        dir.write("d.md", &wide(u16::to_be_bytes, [0xfe, 0xff]));
        for name in ["a.md", "b.md", "c.md", "d.md"] {
            let got = read_text(&dir.path(""), name, 1000).unwrap();
            assert_eq!(got, Text { text: said.into(), cut: false }, "{name}");
        }
        dir.write("e.bin", b"PK\0\0\x01");
        assert!(matches!(read_text(&dir.path(""), "e.bin", 1000), Err(Error::NotText)));
    }

    #[test]
    fn long_text_is_cut_between_letters() {
        let dir = Dir::new();
        dir.write("a.md", "ếếế".as_bytes());
        assert_eq!(read_text(&dir.path(""), "a.md", 7).unwrap(), Text { text: "ếế".into(), cut: true });
        assert_eq!(read_text(&dir.path(""), "a.md", 9).unwrap(), Text { text: "ếếế".into(), cut: false });
    }

    #[test]
    fn imported_files_never_replace_anything() {
        let dir = Dir::new();
        dir.write("Tải về/bìa.tar.gz", b"moi");
        dir.write("Tải về/README", b"doc");
        dir.write("Dự án/bìa.tar.gz", b"cu");
        fs::create_dir_all(dir.path("Dự án/README")).unwrap();
        let root = dir.path("Dự án");
        let src = dir.path("Tải về/bìa.tar.gz");
        assert_eq!(import(&root, &src).unwrap(), "bìa.tar (2).gz");
        assert_eq!(import(&root, &src).unwrap(), "bìa.tar (3).gz");
        assert_eq!(import(&root, &dir.path("Tải về/README")).unwrap(), "README (2)");
        assert_eq!(fs::read(root.join("bìa.tar.gz")).unwrap(), b"cu");
        assert_eq!(fs::read(root.join("bìa.tar (2).gz")).unwrap(), b"moi");
        assert_eq!(fs::read(&src).unwrap(), b"moi");
        let time = |p: &Path| p.metadata().unwrap().modified().unwrap();
        assert_eq!(time(&root.join("bìa.tar (2).gz")), time(&src));
    }

    #[test]
    fn importing_a_file_already_inside_does_nothing() {
        let dir = Dir::new();
        dir.write("Dự án/ảnh/a.png", b"x");
        let root = dir.path("Dự án");
        assert_eq!(import(&root, &root.join("ảnh/a.png")).unwrap(), "ảnh/a.png");
        assert_eq!(fs::read_dir(root.join("ảnh")).unwrap().count(), 1);
        assert!(matches!(import(&root, &dir.path("")), Err(Error::NotAFile)));
        assert!(matches!(import(&dir.path("mất"), &root.join("ảnh/a.png")), Err(Error::NoFolder(_))));
    }
}
