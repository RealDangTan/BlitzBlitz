//! Xuất board ra file. SVG được chép từ chính những gì đang vẽ trên màn hình, nên kiểu món nào đẹp lên thì file cũng đẹp
//! theo. PNG và PDF là ảnh chụp lại SVG đó.
//!
//! | File | Phần việc |
//! |---|---|
//! | `plan` | Xuất những món nào, chia mấy trang, to bao nhiêu, file tên gì |
//! | `trace` | Đọc từng món trên trang ra SVG |
//! | `ink` | Đổi từ CSS sang SVG: màu, khung bo góc, bóng, chữ chia dòng |
//! | `paper` | Nhúng ảnh và phông, rồi ra PNG |
//! | `pdf` | Ghi file PDF |

mod ink;
pub mod paper;
mod pdf;
pub mod plan;
pub mod trace;

pub use plan::{Format, Reach};
