// Hai crate cùng có mô-đun `prelude`; không ai gọi tên đó qua đây.
#![allow(ambiguous_glob_reexports)]

pub use ::parts::*;
pub use crate::*;
pub use blitz_core::list::Key;
pub use blitz_core::{Plan, Spot, Tag};
pub use kit::prelude::*;
pub use kit::view::Word;
