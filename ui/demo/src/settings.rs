//! Năm món trong Thùng rác trên bản vẽ (SettingsScreen), id `b1` tới `b5`.

use blitz_core::model::{Board, BoardFolder, Folder, Section, Sticky, Task};
use blitz_core::time::DAY_MS;
use blitz_core::{Hue, Record};

/// `folder` là thư mục board mà "Logo thử lần 1" từng nằm.
pub fn trash(folder: &str) -> Vec<Record> {
    let now = crate::clock().now;
    let gone = |days: i64| Some(now - days * DAY_MS);
    let made = gone(30);
    vec![
        Task { id: "b1".into(), created: made, title: "Đặt vé tàu về quê".into(), folder: Some("personal".into()), trashed: gone(0), ..Task::default() }.into(),
        Board { id: "b2".into(), created: made, name: "Logo thử lần 1".into(), folder: folder.into(), trashed: gone(1), ..Board::default() }.into(),
        Folder { id: "b3".into(), created: made, name: "Chuyến Đà Lạt".into(), hue: Hue::Pink, trashed: gone(4), ..Folder::default() }.into(),
        Section { id: "b4".into(), created: made, name: "Để đọc sau".into(), hue: Hue::Grape, trashed: gone(6), ..Section::default() }.into(),
        Sticky { id: "b5".into(), created: made, text: "Số wifi quán cũ".into(), hue: Hue::Yellow, trashed: gone(22), ..Sticky::default() }.into(),
    ]
}

/// Thư mục board có tên như trên bản vẽ này. Các màn khác không có nó, nên chỉ trang trưng bày dùng.
pub fn ideas() -> Record {
    BoardFolder { id: "y-tuong".into(), created: Some(crate::clock().now), name: "Ý tưởng".into(), ..BoardFolder::default() }.into()
}
