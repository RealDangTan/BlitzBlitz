//! Đọc Linked folder tại chỗ, tạo ảnh thu nhỏ và theo dõi thay đổi.
//!
//! Crate này không sửa, đổi tên hay xóa file gốc (ADR 0004). Chỗ duy nhất nó ghi vào thư mục của người dùng là
//! [`import`], và hàm đó chỉ thêm file mới.

mod browse;
mod error;
mod image;
#[cfg(not(target_os = "android"))]
mod open;
#[cfg(target_os = "android")]
#[path = "open_off.rs"]
mod open;
mod path;
mod scan;
mod watch;

pub use browse::{dirs, roots};
pub use error::{Error, Result};
pub use image::{Packed, keep, pack, read_qr, sweep_thumbs, thumb};
pub use open::{open, open_web, reveal};
pub use path::{Text, import, read_text, resolve};
pub use scan::{Scan, scan};
pub use watch::Watcher;

#[cfg(test)]
mod testing;
