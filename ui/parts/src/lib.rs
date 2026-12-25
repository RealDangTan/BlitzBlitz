//! Component dùng chung cỡ lớn. Mỗi file ứng với một file `.dc.html` cùng tên trên bản vẽ.
//!
//! Chúng nhận dữ liệu qua prop và báo ra qua `On<T>`; màn hình là nơi nối vào kho dữ liệu.
#![recursion_limit = "256"]

mod alarm_mark;
mod attach;
mod attach_menu;
mod calendar;
mod coin_tag;
mod count_card;
mod count_paper;
mod count_picker;
mod date_pager;
mod date_pages;
mod date_picker;
mod dom;
mod draft;
mod folder_pick;
mod grip;
mod icon_book;
mod icon_pick;
mod markdown_doc;
mod mini_matrix;
mod month_pick;
mod note_card;
mod note_chip;
mod page;
mod photo;
mod photo_viewer;
mod place_menu;
pub mod prelude;
mod reminder_card;
mod section_card;
mod shop_art;
mod sub_tools;
mod tag_menu;
mod task_panel;
mod task_row;
mod time_wheel;

pub use alarm_mark::*;
pub use attach::*;
pub use attach_menu::*;
pub use coin_tag::*;
pub use count_card::*;
pub use count_paper::*;
pub use count_picker::*;
pub use date_pager::*;
pub use date_picker::*;
pub use folder_pick::*;
pub use grip::*;
pub use icon_pick::*;
pub use markdown_doc::*;
pub use mini_matrix::*;
pub use note_card::*;
pub use note_chip::*;
pub use photo::*;
pub use photo_viewer::*;
pub use place_menu::*;
pub use reminder_card::*;
pub use section_card::*;
pub use shop_art::*;
pub use sub_tools::*;
pub use tag_menu::*;
pub use task_panel::*;
pub use task_row::*;
pub use time_wheel::*;
