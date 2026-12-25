//! Màn Cài đặt và màn chào lần đầu. Bên ngoài chỉ cần [`SettingsScreen`], [`OnboardScreen`] và [`State`].
//!
//! | Thư mục | Có gì |
//! |---|---|
//! | `state.rs` | Trạng thái giao diện và những gì vừa hỏi được từ phần nền |
//! | `screen/` | `SettingsScreen`. Mỗi trang cài đặt là một file, trả về các nhóm dòng để màn vẽ |
//! | `onboard/` | `OnboardScreen` |
//! | `join.rs` | Ô nhập mã ghép, dùng ở cả hai màn |
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
#![recursion_limit = "512"]

mod join;
mod onboard;
pub mod parts;
pub mod prelude;
mod screen;
mod state;

pub use onboard::OnboardScreen;
pub use parts::*;
pub use screen::SettingsScreen;
pub use state::*;
