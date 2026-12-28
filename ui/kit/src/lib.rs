//! Component dùng chung, kho dữ liệu của giao diện và cầu nối với phần nền.
#![recursion_limit = "256"]

pub mod app;
pub mod back;
pub mod bridge;
#[cfg(feature = "demo")]
pub mod demo;
pub mod due;
pub mod each;
pub mod geo;
pub mod keys;
pub mod motion;
pub mod on;
pub mod parts;
pub mod prelude;
pub mod screen;
pub mod sort;
pub mod view;
