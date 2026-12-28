//! Màn Tasks. Bên ngoài chỉ cần [`TasksScreen`] và [`State`].
//!
//! | Thư mục | Có gì |
//! |---|---|
//! | `state.rs` | Trạng thái giao diện, dùng chung cho cả crate |
//! | `screen/` | `TasksScreen`, dock, bảng, danh sách, kéo thả, thanh Add task, bảng chi tiết, lời của Zét |
//! | `views/` | Lịch, bản đồ ưu tiên, giọng nói, chat. `screen/` đặt chúng vào đúng chỗ |
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
#![recursion_limit = "512"]

pub mod parts;
pub mod prelude;
pub mod screen;
mod state;
pub mod views;

pub use self::parts::*;
pub use screen::{Anchor, Card, CarriedLine, Column, DueCorner, DueFull, SCROLLER, TasksScreen, WideRow, fade, first_seat, listen_due, places, room, seat_lives, seat_name};
pub use state::*;
pub use views::BoardZet;
