//! Component nhỏ của màn Cài đặt, mỗi file một component cùng tên trên bản vẽ.

mod corner_pick;
mod key_combo;
mod pair_card;
mod pick_button;
mod set_card;
mod set_control;
mod set_row;
mod state_tag;
mod stepper;
mod widget_art;
mod widget_card;

pub use corner_pick::CornerPick;
pub use key_combo::KeyCombo;
pub use pair_card::PairCard;
pub use pick_button::PickButton;
pub use set_card::SetCard;
pub use set_control::*;
pub use set_row::*;
pub use state_tag::StateTag;
pub use stepper::Stepper;
pub use widget_art::WidgetArt;
pub use widget_card::*;
