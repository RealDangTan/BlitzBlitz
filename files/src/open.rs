//! Mở file bằng phần mềm gốc, hoặc chỉ ra nó trong File Explorer.

use crate::error::{Error, Result, at};
use std::io;
use std::path::Path;

/// Với những loại này, "mở" nghĩa là chạy chương trình: bấm nhầm một file `.js` là Windows chạy nó.
const RUNS: &[&str] = &[
    "exe", "com", "scr", "pif", "bat", "cmd", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "msi", "msp",
    "msix", "appx", "appinstaller", "cpl", "msc", "reg", "jar", "lnk", "url", "scf", "application", "gadget", "chm",
    "py", "pyw", "sh",
];

/// Mở bằng app mặc định của Windows. File chạy được thì chỉ hiện trong File Explorer, không tự chạy.
pub fn open(path: &Path) -> Result<()> {
    if runs(path) {
        return reveal(path);
    }
    path.metadata().map_err(at(path))?;
    opener::open(path).map_err(|e| failed(path, e))
}

/// Mở File Explorer và chọn sẵn file đó.
pub fn reveal(path: &Path) -> Result<()> {
    path.metadata().map_err(at(path))?;
    opener::reveal(path).map_err(|e| failed(path, e))
}

/// Mở một địa chỉ web, thư hay số điện thoại bằng app mặc định. Bên gọi phải chắc đó đúng là một địa chỉ như vậy.
pub fn open_web(address: &str) -> Result<()> {
    opener::open(address).map_err(|e| failed(Path::new(address), e))
}

fn runs(path: &Path) -> bool {
    // Windows bỏ dấu chấm và khoảng trắng ở cuối tên.
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let ext = name.trim_end_matches(['.', ' ']).rsplit_once('.').map(|(_, ext)| ext.to_lowercase());
    ext.is_some_and(|e| RUNS.contains(&e.as_str()))
}

fn failed(path: &Path, err: opener::OpenError) -> Error {
    Error::File { path: path.to_owned(), err: io::Error::other(err) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Không gọi `open` và `reveal` thật trong test vì chúng bật cửa sổ lên màn hình của người dùng.
    #[test]
    fn programs_and_scripts_are_never_run() {
        for name in ["app.js", "cài đặt.EXE", "a.bat ", "b.ps1.", "lối tắt.lnk"] {
            assert!(runs(Path::new(name)), "{name}");
        }
        for name in ["bìa.png", "js", "ghi chú.md", "exe.pdf", "thư mục"] {
            assert!(!runs(Path::new(name)), "{name}");
        }
        assert!(matches!(open(Path::new(r"Z:\không có\a.png")), Err(Error::NoFile(_))));
    }
}
