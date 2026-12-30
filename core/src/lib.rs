//! Kiểu dữ liệu và luật của BlitzBlitz.
//!
//! Crate này không đọc ghi gì và không tự xem đồng hồ, nên cùng một luật chạy được trong app Windows, Android,
//! trong giao diện (WebAssembly) và trong test.
//!
//! Đường đi của một thay đổi: giao diện gửi [`act::Action`] → [`act::run`] áp luật và ghi vào
//! [`ledger::Ledger`] → ra một [`ledger::Commit`] để cất, để gửi sang máy khác và để vẽ lại.

pub mod act;
pub mod ask;
pub mod blocks;
pub mod cloud;
pub mod coins;
pub mod count;
pub mod data;
pub mod deck;
pub mod feel;
pub mod flow;
pub mod fmt;
pub mod focus;
pub mod glance;
pub mod habits;
pub mod id;
pub mod isle;
pub mod jar;
pub mod lang;
pub mod ledger;
pub mod list;
pub mod lunar;
pub mod model;
pub mod myself;
pub mod note;
pub mod nudge;
pub mod otp;
pub mod paint;
pub mod progress;
pub mod recap;
pub mod remind;
mod repeat;
pub mod rewards;
pub mod rules;
pub mod samples;
pub mod scene;
pub mod shape;
pub mod shop;
pub mod stamp;
pub mod time;
pub mod today;
pub mod tongue;
pub mod web;
pub mod wins;
pub mod wire;

pub use lang::Lang;
pub use data::{Data, FRONT, INBOX, Kind, ME, PREFS, Record};
pub use model::*;
pub use time::{Clock, Day, Millis, Minute};
