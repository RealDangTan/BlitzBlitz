//! Màn Habit. Bên ngoài chỉ cần [`HabitScreen`] và [`State`].
//!
//! | Thư mục | Có gì |
//! |---|---|
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ, cộng thêm câu nói về habit, Cue và hai mức |
//! | `plan.rs` | Chỗ đứng của mọi thứ trên canvas, và khung nhìn vào nó. Chỉ tính toán, không đụng tới trang |
//! | `state.rs` | Trạng thái giao diện, sống ở gốc app |
//! | `screen/` | `HabitScreen`: canvas, camera, kéo thả, form, bảng chi tiết |
#![recursion_limit = "512"]

mod dom;
pub mod parts;
mod plan;
pub mod prelude;
mod screen;
mod state;

pub use self::parts::*;
pub use screen::HabitScreen;
pub use state::*;
