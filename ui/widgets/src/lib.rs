//! Widget ngoài desktop: thanh widget, các widget ghim, Zét và thẻ nhắc. Bên ngoài chỉ cần [`Desk`], và
//! [`IsleSheet`] để chơi Đảo nhỏ trên điện thoại.
//!
//! | Nơi | Có gì |
//! |---|---|
//! | `parts/` | Component nhỏ, mỗi file một file cùng tên trên bản vẽ |
//! | `desk/place.rs` | Phép tính thuần: đổi tọa độ, cửa sổ nào vẽ widget nào, giữ widget trong màn |
//! | `desk/rows.rs` | Phép tính thuần: chữ và danh sách lấy từ dữ liệu |
//! | `desk/order.rs` | Xếp lại chỗ các widget trong thanh: kéo lên xuống, menu chuột phải |
//! | `desk/tuck.rs` | Thứ nép vào mép màn hình: khi nào chỉ ló cái tai, khi nào trượt hẳn ra |
//! | `desk/pomo.rs` | Đồng hồ Pomodoro: chọn việc, độ dài, chuông; dùng chung cho thanh và đồng hồ ghim |
//! | `desk/isle.rs` | Đảo nhỏ, trò nuôi thú: khung và trạng thái; từng trang ở `desk/isle/` |
//! | `desk/more/` | Ba mươi widget thêm sau, mỗi file một widget; khung chung là `Pinned` trong `mod.rs` |
//! | `desk/state.rs` | Trạng thái của lớp trên desktop, và việc cần làm khi bấm, kéo, gõ |
//! | `sound.rs` | Tiếng chuông |
//! | `air.rs` | Âm nền: tự tạo tiếng mưa, tiếng sóng... rồi phát lặp lại |
#![recursion_limit = "512"]

pub mod air;
pub mod desk;
pub mod parts;
pub mod prelude;
pub mod sound;

pub use desk::{Desk, IsleSheet};
