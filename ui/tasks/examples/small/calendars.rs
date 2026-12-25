//! Lịch ngày, tháng, năm với dữ liệu mẫu của bản vẽ, nơi hôm nay là 23/12/2026.
use blitz_core::time::{add_days, add_months};
use blitz_core::{Plan, fmt};
use kit::demo::Props;
use tasks::prelude::*;

pub fn show(name: &str, p: &Props) -> Option<AnyView> {
    let phone = p.flag("phone");
    let today = Day::from_ymd_opt(2026, 12, 23).unwrap();
    let on = move |n: i64| add_days(today, n);
    let line = move |id: &str, title: &str, hue, from: i64, to: i64| CalLine { hue, ..CalLine::new(id, title, Plan { start: on(from), end: on(to) }) };
    Some(match name {
        "CalendarBar" => view! {
            <CalendarBar title=p.text("title") tip=p.text("tip") hue=p.word("hue") long=p.flag("long") before=p.flag("before") after=p.flag("after") done=p.flag("done") selected=p.flag("selected") lifted=p.flag("lifted") due=p.flag("due")
                high=p.num("high") on_open=p.on("onOpen") on_grab=p.on("onGrab") />
        }
        .into_any(),
        "CalendarNav" => {
            let span = match p.word("span") {
                "day" => Span::Day,
                "year" => Span::Year,
                _ => Span::Month,
            };
            view! { <CalendarNav span=span title=p.text("title") off=p.flag("off") phone=phone on_span=|_| () on_prev=p.on("onPrev") on_next=p.on("onNext") on_today=p.on("onToday") /> }.into_any()
        }
        "DayGrid" => {
            let day = p.num("day") as i64;
            let at = |id: &str, title: &str, hue, pr, effort: usize, time: &str| {
                let mut t = line(id, title, hue, day, day);
                (t.pr, t.effort, t.time) = (pr, Effort::ALL[effort], fmt::parse_time(time));
                t
            };
            let tasks = vec![
                at("a", "Gọi quán chốt lịch chụp", "sky", "high", 0, "9:00"),
                at("b", "Cập nhật CV", "sky", "medium", 1, "9:30"),
                at("c", "Họp nhanh với Linh", "grape", "none", 1, "10:00"),
                at("d", "Vẽ 3 phương án màn chọn góc ngồi", "coral", "high", 2, "13:00"),
                CalLine { effort: Effort::ALL[3], pr: "high", ..line("e", "Viết study case đặt bàn", "sky", day - 6, day + 2) },
                at("f", "Gọi cho mẹ", "sky", "medium", 0, ""),
            ];
            view! { <DayGrid day=on(day) today=today tasks=tasks now=fmt::parse_time(&p.text("now")) high="700px" over=p.text("over") phone=phone /> }.into_any()
        }
        "MonthGrid" => {
            let tasks = vec![line("a", "Viết study case đặt bàn", "sky", -6, 2), line("b", "Gửi báo giá", "coral", 0, 0), line("c", "Dọn tủ sách", "pink", 3, 4)];
            view! { <MonthGrid month=add_months(today, p.num("month") as i32) today=today tasks=tasks over=p.text("over") rows=p.num("rows") as usize picked=Some(on(p.num("picked") as i64)) phone=phone /> }.into_any()
        }
        "YearHeat" => {
            let year = p.num("year") as i32;
            let first = Day::from_ymd_opt(year, 1, 1).unwrap();
            let days = blitz_core::time::days_between(first, Day::from_ymd_opt(year, 12, 31).unwrap());
            let log = (0..=days).map(|i| load(blitz_core::time::days_between(today, add_days(first, i)), blitz_core::time::weekday(add_days(first, i)))).collect::<Vec<_>>();
            view! { <YearHeat year=year today=today log=log side=p.flag("side") cols=p.num("cols") as usize least=p.num("least") phone=phone /> }.into_any()
        }
        _ => return None,
    })
}

/// Số việc giả cho từng ngày, cùng phép tính với bản vẽ.
fn load(n: i64, weekday: u8) -> DayLoad {
    let r = |k: f64| {
        let x = (n as f64 * 12.9898 + k * 78.233).sin() * 43758.5453;
        x - x.floor()
    };
    let top = if weekday >= 5 { 4.0 } else { 9.0 };
    let count = if n > 6 { 0 } else { (r(1.0).powf(1.4) * top + 0.5).floor() as usize };
    let names = (0..count).map(|i| ["Trả lời mail khách", "Sửa banner", "Đi chợ", "Đọc 1 chương", "Dọn bàn"][(r(i as f64 + 2.0) * 5.0) as usize].to_owned()).collect();
    DayLoad { count, did: if n < 0 { count } else { 0 }, names }
}
