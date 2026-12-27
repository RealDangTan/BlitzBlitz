//! Màn Board: mặt vẽ, dock thư mục và lưới board. Bên ngoài chỉ cần `BoardScreen` và `State`.
//!
//! | Nơi | Có gì |
//! |---|---|
//! | `thing.rs` | Một món trên board, đọc từ bản ghi kèm Task của nó |
//! | `style.rs` | Phông chữ, nét viền, nền và đầu mũi tên: có những kiểu nào, đọc ra từ bản ghi thế nào |
//! | `geo.rs`, `snap.rs`, `wire.rs`, `thumb.rs` | Phép tính thuần: chỗ trống, phóng to, hút thẳng hàng, mũi tên, hình thu nhỏ |
//! | `preset/` | Các mẫu board: mỗi mẫu một file JSON, và cách xếp chỗ cho nó |
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
//! | `screen/` | `BoardScreen` |
#![recursion_limit = "512"]

mod dom;
pub mod geo;
pub mod parts;
pub mod prelude;
pub mod preset;
mod screen;
pub mod snap;
pub mod style;
pub mod thing;
pub mod thumb;
pub mod wire;

pub use screen::*;
