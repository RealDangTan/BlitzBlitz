//! Dữ liệu mẫu của bản vẽ, để so từng màn với bản vẽ và để mở app trong trình duyệt. Không có trong bản phát hành.
//!
//! Hôm nay luôn là thứ Năm 24/12/2026. Mỗi file do người làm màn đó giữ; các màn dùng chung bản ghi của nhau
//! bằng id cố định.

pub mod boards;
pub mod counts;
pub mod habits;
pub mod notes;
pub mod profile;
pub mod settings;
pub mod tasks;

use blitz_core::ledger::{Ledger, Stored, Write};
use blitz_core::{Clock, Record};

/// 24/12/2026, 9:41, giờ Việt Nam. Cùng giờ với trang trưng bày của `kit`.
pub fn clock() -> Clock {
    Clock::new(1_798_080_060_000, 420)
}

/// Biến các bản ghi thành thứ phần nền đưa cho giao diện lúc mở.
pub fn stored(records: impl IntoIterator<Item = Record>) -> Vec<Stored> {
    let mut ledger = Ledger::new("mau");
    let writes = records.into_iter().map(Write::put).collect();
    ledger.commit(clock().now, "mau".into(), writes);
    ledger.all_stored().collect()
}

/// Mọi thứ của mọi màn, cho bản app chạy thử trong trình duyệt.
pub fn everything() -> Vec<Stored> {
    let all = [tasks::records(), notes::records(&clock()), counts::records(), habits::records(), boards::records(), profile::records(), settings::trash("mood")];
    stored(all.into_iter().flatten())
}
