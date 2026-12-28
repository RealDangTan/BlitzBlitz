//! AI chạy bằng gói có sẵn trên máy (Codex, Claude Code) hoặc bằng máy chủ API người dùng tự chọn, nghe tiếng Việt, và nói
//! chuyện với hệ thống khác qua MCP.
//!
//! Mọi hàm ở đây đều chờ tới khi xong, nên nơi gọi chạy chúng ở một luồng riêng. Việc nào lâu thì nhận một
//! [`Stop`] để người dùng dừng được. Không hàm nào ghi vào dữ liệu của app: AI chỉ trả về bản nháp hoặc đề nghị.

mod api;
mod chat;
pub mod deck;
mod draft;
mod fetch;
pub mod mcp;
mod myself;
mod names;
mod net;
pub mod page;
mod quick;
mod run;
mod spoken;
mod tool;
pub mod update;
pub mod voice;
mod words;

pub use api::Api;
pub use chat::{Around, chat};
pub use draft::drafts;
pub use myself::myself;
pub use quick::quick;
pub use spoken::spoken;
pub use tool::{Brain, Tool, login, status};

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Nút dừng. Mọi bản sao là cùng một nút.
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stop(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Thư mục tạm của một test, tự xóa khi test đó xong.
#[cfg(test)]
pub(crate) fn temp(name: &str) -> std::path::PathBuf {
    use std::path::PathBuf;

    struct Used(Vec<PathBuf>);
    impl Drop for Used {
        fn drop(&mut self) {
            for dir in &self.0 {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }
    thread_local!(static USED: std::cell::RefCell<Used> = const { std::cell::RefCell::new(Used(vec![])) });

    let dir = std::env::temp_dir().join(format!("blitz {} {name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    USED.with_borrow_mut(|u| u.0.push(dir.clone()));
    dir
}
