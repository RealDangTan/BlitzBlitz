//! Component nhỏ của màn Tasks. Mỗi file ứng với một file cùng tên trên bản vẽ.
//!
//! Chúng nhận dữ liệu qua prop và báo ra qua `On<T>`, kèm id của dòng khi là danh sách (`lines.rs`).

mod add_section;
mod add_task_bar;
mod archive_view;
mod bar_button;
mod cal;
mod calendar_bar;
mod calendar_nav;
mod chat_past;
mod chat_trace;
mod corner_toolbox;
mod day_grid;
pub(crate) mod dom;
mod done_card;
mod drag_tile;
mod filter_menu;
mod habit_row;
mod lines;
mod list_group;
mod map;
mod media_card;
mod month_grid;
mod priority_map;
mod section_column;
mod task_item;
mod year_heat;
mod zet_chat;
mod zet_talk;

pub use add_section::*;
pub use add_task_bar::*;
pub use archive_view::*;
pub use bar_button::*;
pub use cal::*;
pub use calendar_bar::*;
pub use calendar_nav::*;
pub use chat_past::*;
pub use chat_trace::*;
pub use corner_toolbox::*;
pub use day_grid::*;
pub use done_card::*;
pub use drag_tile::*;
pub use filter_menu::*;
pub use habit_row::*;
pub use lines::*;
pub use list_group::*;
pub use map::*;
pub use media_card::*;
pub use month_grid::*;
pub use priority_map::*;
pub use section_column::*;
pub use task_item::*;
pub use year_heat::*;
pub use zet_chat::*;
pub use zet_talk::*;
