//! Các kiểu xem lớn và phần nói chuyện với Zét. `screen/` đặt chúng vào đúng chỗ như bản vẽ.
//!
//! Mỗi component dưới đây không nhận prop: lấy mọi thứ từ `State::here()`, tự ẩn khi chưa tới lượt.
//!
//! | Component | Trên bản vẽ (TasksScreen) | Nằm ở |
//! |---|---|---|
//! | `MatrixView` | `isMatrix` | trong `boardRef` |
//! | `CalendarView` | `calDesk`, `calPhone` | trong `boardRef` |
//! | `CalendarTop` | `navTop` | thanh trên |
//! | `NodaySheet` | `nodayUp` | cuối màn, điện thoại |
//! | `PullTip` | `pulling` | cuối màn |
//! | `ChatPop`, `ChatSheet` | `chatPop`, `chatSheet` | trong `boardRef`; cuối màn |
//!
//! Hàm mà `screen/` gọi: `chat_on(s)`, `open_chat(s)`, `close_chat(s)`, `listen(s)`, `finish_voice(s)`,
//! `leave_voice(s)`, `close_voice(s)`, `hand_over(s)`, `added(s, …)`, `read_pasted(s, …)`, `undo_pasted(s)`.
//!
//! Những thứ `screen/` có sẵn cho các component này, đều là hàm của [`State`](crate::State):
//! `open(id)`, `toggle(id)`, `grab(Carry, PointerEvent)`, `menu_at(...)`, `reveal(id)`, `focus_bar()`, `light(id)`,
//! `task_line(...)`, `lanes()`, và component `Column` vẽ một nhóm đã nối đủ mọi nút.

mod cal_data;
mod calendar;
mod chat;
mod ear;
mod matrix;
mod mic;
mod offer;
mod past;
mod pull;
mod spoken;
mod trace;
mod voice;

pub use calendar::*;
pub use chat::*;
pub use matrix::*;
pub use pull::PullTip;
pub use spoken::{Added, added, hand_over};
pub use voice::*;
