//! Màn Profile: người dùng là ai, đã làm được gì, và các Project cùng thư mục của chúng.
//! Bên ngoài chỉ cần [`ProfileScreen`] và [`State`].
//!
//! | Chỗ | Có gì |
//! |---|---|
//! | `state.rs` | Trạng thái giao diện, dùng chung cho cả crate |
//! | `model.rs` | Project lồng nhau, file trong một chỗ, chia cột. Không đụng tới trang |
//! | `shelf.rs` | Đọc Linked folder và ghi chú trong đó, và hình của từng file |
//! | `screen/` | `ProfileScreen` và từng vùng của nó |
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
#![recursion_limit = "512"]

mod dom;
mod model;
mod parts;
pub mod prelude;
mod screen;
mod shelf;
mod state;

pub use model::*;
pub use parts::*;
pub use screen::ProfileScreen;
pub use shelf::*;
pub use state::*;
