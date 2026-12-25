//! Component nhỏ của màn Habit. Chúng nhận dữ liệu qua prop và báo ra qua `On<T>`.

mod cue_pick;
mod habit_form;
mod habit_legend;
mod habit_log;
mod habit_panel;
mod habit_photo;
mod habit_schedule;
mod habit_sentence;
mod month_dots;
mod section_pill;
mod two_amounts;
mod year_dots;

pub use cue_pick::*;
pub use habit_form::*;
pub use habit_legend::*;
pub use habit_log::*;
pub use habit_panel::*;
pub use habit_photo::*;
pub use habit_schedule::*;
pub use habit_sentence::*;
pub use month_dots::*;
pub use section_pill::*;
pub use two_amounts::*;
pub use year_dots::*;

/// Kiểu chữ nhỏ đứng trên một nhóm ô, như "Section" hay "Màu".
pub(crate) const CAPTION: &str = "font-size: 13px; line-height: 1.2; font-weight: 800; color: var(--ink-3)";
/// Tiêu đề một phần của bảng chi tiết.
pub(crate) const HEADING: &str = "margin: 0; flex: 1; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15";
/// Ô nhập một dòng, cùng kiểu với ô tên habit nhưng thấp hơn.
pub(crate) const FIELD: &str = "width: 100%; min-width: 0; height: 42px; box-sizing: border-box; padding: 0 12px; border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 12px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 15px Nunito, sans-serif";
