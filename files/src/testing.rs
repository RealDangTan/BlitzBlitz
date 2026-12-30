use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// Thư mục tạm trong `.tools/tmp`, tự xóa khi xong.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new() -> Dir {
        static N: AtomicU32 = AtomicU32::new(0);
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.tools/tmp");
        fs::create_dir_all(&base).unwrap();
        let dir = dunce::canonicalize(base).unwrap().join(format!(
            "files {} {} thử",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        if rel.is_empty() { self.0.clone() } else { self.0.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)) }
    }

    pub fn write(&self, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
pub fn link_dir(link: &Path, to: &Path) {
    std::os::unix::fs::symlink(to, link).unwrap();
}

/// Junction của Windows, tạo được mà không cần quyền quản trị.
#[cfg(windows)]
pub fn link_dir(link: &Path, to: &Path) {
    let done = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(to).output().unwrap();
    assert!(done.status.success(), "{done:?}");
}
