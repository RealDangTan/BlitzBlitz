//! Các habit trên bản vẽ (HabitScreen). Id giữ như bản vẽ: section `s1` tới `s3`, habit `h1` tới `h10`, ghi chú `i1`,
//! ảnh `i2`.
//!
//! Bản vẽ đếm theo tháng dương lịch, app đếm 30 ngày gần nhất. Vì vậy 23 ngày vừa qua giữ đúng những ngày đã làm trên
//! bản vẽ, còn lượt của tháng trước dồn vào đầu tháng, ngoài 30 ngày đó. Số trên bong bóng nhờ vậy giống bản vẽ.

use blitz_core::rules::SETTLE_DAYS;
use blitz_core::time::{add_days, clamp_day, days_in_month};
use blitz_core::{Amount, Clock, Completion, Cue, Day, Did, Habit, HabitGroup, HabitPin, Hue, Record};

/// Bản vẽ kể 23 ngày đầu tháng 12, hôm nay là ngày 23.
const DAYS: i64 = 23;
const YEAR: i32 = 2026;

/// Một dòng của bảng mẫu.
struct Row {
    group: &'static str,
    name: &'static str,
    icon: &'static str,
    goal: Option<u8>,
    /// Số lần mỗi tháng, từ tháng 1 tới tháng 11.
    year: [u32; 11],
    /// Những ngày đã làm trong 23 ngày qua, 23 là hôm nay. Ghi hai lần một ngày thì lặp lại.
    lately: Vec<i64>,
    note: &'static str,
}

fn all_but(skip: &[i64]) -> Vec<i64> {
    (1..=DAYS).filter(|d| !skip.contains(d)).collect()
}

fn rows() -> Vec<Row> {
    let row = |group, name, icon, goal, year, lately, note| Row { group, name, icon, goal, year, lately, note };
    vec![
        row("s1", "Uống nước", "glass-water", None, [18, 20, 24, 22, 26, 25, 27, 26, 24, 28, 27], [all_but(&[23]), vec![21]].concat(), "Một cốc lúc ngủ dậy, một cốc trước mỗi bữa ăn."),
        row("s1", "Tập gym", "dumbbell", Some(4), [6, 8, 9, 8, 10, 12, 11, 9, 12, 13, 12], vec![2, 4, 5, 7, 9, 11, 12, 14, 16, 18, 19, 21], "Đi buổi sáng, trước khi mở máy."),
        row("s1", "Ngủ trước 23h", "moon", None, [4, 5, 3, 6, 7, 8, 6, 5, 7, 8, 9], vec![1, 3, 6, 7, 10, 13, 15, 20, 22], ""),
        row("s1", "Đi bộ", "footprints", Some(2), [12, 10, 9, 8, 7, 9, 6, 8, 7, 6, 8], vec![5, 8, 12, 15, 19, 23], "20 phút quanh hồ là đủ."),
        row("s2", "Vẽ mỗi ngày", "brush", None, [10, 12, 14, 13, 15, 16, 14, 15, 17, 16, 18], all_but(&[3, 8, 12, 17, 20]), ""),
        row("s2", "Chụp ảnh", "camera", Some(2), [2, 3, 5, 4, 6, 7, 5, 4, 3, 4, 3], vec![6, 13, 19, 20], ""),
        row("s3", "Đọc sách", "book-open", None, [15, 16, 18, 17, 20, 19, 21, 20, 22, 21, 22], all_but(&[9, 23]), "10 trang trước khi ngủ."),
        row("s3", "Tiếng Anh", "message-circle", Some(5), [0, 0, 0, 0, 8, 10, 12, 11, 13, 12, 14], vec![1, 2, 4, 7, 8, 9, 11, 14, 15, 16, 18, 21, 22, 23], ""),
        row("s3", "Viết nhật ký", "pencil", Some(3), [5, 6, 5, 7, 6, 8, 7, 6, 8, 9, 9], vec![2, 4, 7, 9, 11, 14, 16, 18, 21, 23], ""),
        row("s3", "Thiền", "leaf", Some(2), [3, 4, 3, 5, 4, 6, 5, 6, 4, 5, 6], vec![3, 6, 13, 17, 22], ""),
    ]
}

/// Rải `n` lượt ra các ngày của một tháng, mỗi habit và mỗi tháng một kiểu, như bản vẽ.
fn scatter(n: u32, month: u32, seed: u32, len: u32) -> Vec<u32> {
    let mut days: Vec<u32> = vec![];
    for i in 0..n {
        let x = (f64::from(i + 1) * 12.9898 + f64::from(seed) * 78.233 + f64::from(month - 1) * 37.7).sin().abs();
        let mut d = (1 + ((f64::from(i) + x) * f64::from(len) / f64::from(n)) as u32).min(len);
        while days.contains(&d) && d < len {
            d += 1;
        }
        days.push(d);
    }
    days
}

fn group(id: &str, name: &str, hue: Hue, order: f64) -> HabitGroup {
    HabitGroup { id: id.into(), created: Some(1), name: name.into(), hue, order, ..HabitGroup::default() }
}

fn hue_of(group: &str) -> Hue {
    match group {
        "s1" => Hue::Coral,
        "s2" => Hue::Grape,
        _ => Hue::Sky,
    }
}

fn habit(i: usize, r: &Row) -> Habit {
    let id = format!("h{}", i + 1);
    // Bản vẽ chưa có Cue và hai mức, nên chỉ vài habit có, đủ để xem thử.
    let cue = match id.as_str() {
        "h2" => Some(Cue::Text("ngủ dậy".into())),
        "h3" => Cue::times([22 * 60 + 30]),
        "h7" => Some(Cue::After("h1".into())),
        _ => None,
    };
    let (least, full) = if id == "h7" { ("đọc 1 trang", "đọc 20 phút") } else { ("", "") };
    Habit {
        id,
        created: Some(1),
        name: r.name.into(),
        icon: r.icon.into(),
        hue: hue_of(r.group),
        group: Some(r.group.into()),
        order: i as f64,
        cue,
        least: least.into(),
        full: full.into(),
        weekly_goal: r.goal,
        note: r.note.into(),
        // Coi như đã hỏi "không cần nghĩ" rồi, để câu hỏi không hiện giữa lúc xem mẫu.
        settle_asked: SETTLE_DAYS * 6,
        ..Habit::default()
    }
}

fn note(id: &str, near: &str, text: &str, tilt: f64, w: f64, h: f64) -> HabitPin {
    HabitPin { id: id.into(), created: Some(1), group: Some(near.into()), text: text.into(), hue: Hue::Yellow, tilt, w, h, ..HabitPin::default() }
}

pub fn records() -> Vec<Record> {
    records_at(&crate::clock())
}

/// Như [`records`], với hôm nay là ngày khác. Bản vẽ màn Habit lấy ngày 23/12.
pub fn records_at(clock: &Clock) -> Vec<Record> {
    let today = clock.today();
    let mut out: Vec<Record> = vec![
        group("s1", "Cơ thể", Hue::Coral, 1.0).into(),
        group("s2", "Sáng tạo", Hue::Grape, 2.0).into(),
        group("s3", "Trí óc", Hue::Sky, 3.0).into(),
        note("i1", "s1", "Để chai nước ngay cạnh bàn phím, nhìn thấy là uống", -4.0, 178.0, 100.0).into(),
        HabitPin { media: Some("pic:desk".into()), ..note("i2", "s2", "Góc vẽ mới", 4.0, 168.0, 166.0) }.into(),
    ];
    for (i, r) in rows().iter().enumerate() {
        let h = habit(i, r);
        let mut days: Vec<Day> = vec![];
        for (m, n) in (1..).zip(r.year) {
            // Tháng ngay trước: chỉ lấy phần nằm ngoài 30 ngày gần nhất.
            let len = if m == 11 { DAYS as u32 } else { days_in_month(YEAR, m) };
            days.extend(scatter(n, m, i as u32 + 1, len).into_iter().map(|d| clamp_day(YEAR, m, d)));
        }
        days.extend(r.lately.iter().map(|d| add_days(today, d - DAYS)));
        days.sort();
        for (n, day) in days.into_iter().enumerate() {
            // 8 giờ sáng, để lượt của hôm nay không nằm ở tương lai.
            let at = clock.at(day, 8 * 60) + n as i64;
            let done = Completion {
                id: format!("{}-{n}", h.id),
                created: Some(at),
                what: Did::Habit,
                of: h.id.clone(),
                title: h.name.clone(),
                at,
                tz: clock.tz,
                day,
                amount: Amount::Full,
                // Lịch sử mẫu không cộng XP, để Level của bộ mẫu theo đúng bản vẽ màn Profile.
                xp: false,
                ..Completion::default()
            };
            out.push(done.into());
        }
        out.push(h.into());
    }
    out
}

/// Lần đầu mở app: hai section, ba habit chưa có lượt nào, một lời nhắn.
pub fn starter() -> Vec<Record> {
    let mut out: Vec<Record> = vec![
        group("s1", "Cơ thể", Hue::Coral, 1.0).into(),
        group("s3", "Trí óc", Hue::Sky, 3.0).into(),
        note("i1", "s1", "Làm xong thì nhấn giữ bong bóng. Làm càng nhiều, bong bóng càng to.", -3.0, 236.0, 104.0).into(),
    ];
    for (i, r) in rows().iter().enumerate().filter(|(_, r)| ["Uống nước", "Đi bộ", "Đọc sách"].contains(&r.name)) {
        out.push(Habit { note: String::new(), cue: None, least: String::new(), full: String::new(), ..habit(i, r) }.into());
    }
    out
}
