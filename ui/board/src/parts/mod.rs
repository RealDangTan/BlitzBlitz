//! Component nhỏ của màn Board. Mỗi file ứng với một file cùng tên trên bản vẽ.

mod board_card;
mod board_thumb;
mod flow_box;
mod ink_dot;
mod ink_row;
mod linked_task;
mod many_bar;
mod mood_frame;
mod note_bar;
mod opt_button;
mod photo_drop;
mod pic_pick;
mod preset_tile;
mod select_frame;
mod side_panel;
mod task_pick;

pub use board_card::*;
pub use board_thumb::*;
pub use flow_box::*;
pub use ink_dot::*;
pub use ink_row::*;
pub use linked_task::*;
pub use many_bar::*;
pub use mood_frame::*;
pub use note_bar::*;
pub use opt_button::*;
pub use photo_drop::*;
pub use pic_pick::*;
pub use preset_tile::*;
pub use select_frame::*;
pub use side_panel::*;
pub use task_pick::*;
