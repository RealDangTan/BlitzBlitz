//! Vài đếm ngày, mỗi cái một kiểu thẻ. Không có trên bản vẽ màn Tasks, nên chỉ bản app chạy thử dùng.
//!
//! Nằm xen giữa các việc của `tasks`: `order` lẻ là đứng ngay sau việc có số đó.

use blitz_core::{Again, Count, CountLook, CountUnits, Day, Form, Hue, Record, Task};

fn day(y: i32, m: u32, d: u32) -> Day {
    Day::from_ymd_opt(y, m, d).unwrap_or_default()
}

fn look(look: CountLook, icon: &str) -> Count {
    Count { look, icon: icon.into(), ..Count::default() }
}

pub fn records() -> Vec<Record> {
    let one = |id: &str, title: &str, hue, (section, order): (&str, f64), count| -> Record {
        let created = Some(crate::clock().now);
        Task { id: id.into(), created, touched_at: created, title: title.into(), section: Some(section.into()), order, form: Form::Count, hue: Some(hue), count: Some(count), ..Task::default() }.into()
    };
    let tet = Count { day: day(1990, 1, 27), again: Again::Lunar, ahead: Some(7), ..look(CountLook::Dots, "flower-2") };
    let love = Count { day: day(2024, 7, 24), up: true, units: CountUnits::Months, ..look(CountLook::Frame, "heart") };
    // Đúng ngày của bản mẫu, 24/12.
    let born = Count { day: day(1998, 12, 24), again: Again::Year, ..look(CountLook::Full, "cake") };
    let trip = Count { day: day(2027, 1, 14), units: CountUnits::Weeks, ahead: Some(1), ..look(CountLook::Plain, "plane") };
    vec![
        one("d1", "Tết Nguyên đán", Hue::Coral, ("s1", 1.5), tet),
        one("d2", "Bên nhau", Hue::Pink, ("s2", 3.5), love),
        one("d3", "Sinh nhật Linh", Hue::Yellow, ("s3", 9.5), born),
        one("d4", "Đi Đà Lạt với cả nhà", Hue::Mint, ("s3", 11.5), trip),
    ]
}
