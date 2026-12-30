//! Màn Cài đặt, màn chào lần đầu, và thẻ báo bản mới. Bên ngoài chỉ cần [`SettingsScreen`], [`OnboardScreen`],
//! [`UpdateCard`] và [`State`].
//!
//! | Thư mục | Có gì |
//! |---|---|
//! | `state.rs` | Trạng thái giao diện và những gì vừa hỏi được từ phần nền |
//! | `screen/` | `SettingsScreen`. Mỗi trang cài đặt là một file, trả về các nhóm dòng để màn vẽ |
//! | `onboard/` | `OnboardScreen` |
//! | `update.rs` | Thẻ báo bản mới, và nhóm "Bản cập nhật" của trang Chung |
//! | `join.rs`, `scan.rs` | Nhập mã ghép và quét mã QR bằng camera, dùng ở cả hai màn |
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
#![recursion_limit = "512"]

mod join;
mod onboard;
pub mod parts;
pub mod prelude;
mod scan;
mod screen;
mod state;
mod update;

pub use onboard::OnboardScreen;
pub use parts::*;
pub use screen::SettingsScreen;
pub use state::*;
pub use update::UpdateCard;
