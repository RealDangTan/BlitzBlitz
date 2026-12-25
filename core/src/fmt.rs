//! Chữ cho ngày, giờ, Effort. Mọi màn, widget và lời nhắc dùng chung để nói giống nhau.

use crate::{t, vi};
use crate::lang::english;
use crate::model::*;
use crate::time::*;
use chrono::Datelike;

pub fn weekday_short(d: u8) -> &'static str {
    [t!("T2"), t!("T3"), t!("T4"), t!("T5"), t!("T6"), t!("T7"), t!("CN")][d.min(6) as usize]
}

pub fn weekday_long(d: u8) -> &'static str {
    [t!("Thứ Hai"), t!("Thứ Ba"), t!("Thứ Tư"), t!("Thứ Năm"), t!("Thứ Sáu"), t!("Thứ Bảy"), t!("Chủ nhật")][d.min(6) as usize]
}

/// "24/12", thêm năm khi khác năm nay.
pub fn date(day: Day, today: Day) -> String {
    if day.year() == today.year() {
        format!("{}/{}", day.day(), day.month())
    } else {
        format!("{}/{}/{}", day.day(), day.month(), day.year())
    }
}

/// "Hôm nay", "Ngày mai", "Hôm qua", hoặc "24/12".
pub fn day(day: Day, today: Day) -> String {
    match days_between(today, day) {
        0 => t!("Hôm nay").into(),
        1 => t!("Ngày mai").into(),
        -1 => t!("Hôm qua").into(),
        _ => date(day, today),
    }
}

/// Lúc của một thứ đã cất: "hôm nay, 04:00", "21/12, 04:00". Theo ngày trên lịch chứ không theo giờ bắt đầu ngày mới,
/// vì ghi lúc 2 giờ sáng thì đúng là 2 giờ sáng hôm đó.
pub fn stamp(clock: &Clock, at: Millis) -> String {
    let then = Clock { now: at, ..*clock };
    let (day, today) = (then.wall_day(), clock.wall_day());
    let day = match days_between(day, today) {
        0 => t!("hôm nay").into(),
        1 => t!("hôm qua").into(),
        _ => date(day, today),
    };
    format!("{day}, {}", hhmm(then.minute()))
}

/// "$0,027", "$1,5". Tiền nhỏ thì giữ bốn chữ số lẻ.
pub fn dollars(n: f64) -> String {
    let text = if n >= 1.0 { format!("{n:.2}") } else { format!("{n:.4}") };
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("${}", if english() { text.to_owned() } else { text.replace('.', ",") })
}

/// "24 – 27/12", hoặc như [`day`] khi chỉ có một ngày.
pub fn plan(p: Plan, today: Day) -> String {
    if p.start == p.end {
        return day(p.start, today);
    }
    let same_month = (p.start.year(), p.start.month()) == (p.end.year(), p.end.month());
    let first = if same_month { p.start.day().to_string() } else { format!("{}/{}", p.start.day(), p.start.month()) };
    format!("{first} – {}", date(p.end, today))
}

/// "9:05". Giờ của việc và habit, ở mọi nơi người dùng đọc.
pub fn time(m: Minute) -> String {
    format!("{}:{:02}", m / 60, m % 60)
}

/// "14:00, 15:00 và 17:00".
pub fn times(all: &[Minute]) -> String {
    let all: Vec<String> = all.iter().map(|m| time(*m)).collect();
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => t!("{} và {last}", rest.join(", "), last),
        _ => all.concat(),
    }
}

/// "09:05". Cho cột giờ trong Cài đặt và cho AI đọc.
pub fn hhmm(m: Minute) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// "14:30" hoặc "9:5" thành phút trong ngày.
pub fn parse_time(s: &str) -> Option<Minute> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// "Hôm nay, 15:00 – 16:30, mỗi tuần". Trống khi Task chưa có ngày.
pub fn when(t: &Task, today: Day) -> String {
    let clock = t.time.map(|a| match t.until {
        Some(b) => format!("{} – {}", time(a), time(b)),
        None => time(a),
    });
    [t.plan.map(|p| plan(p, today)), clock, t.repeat.as_ref().map(Repeat::label)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// Lúc làm một Sub-task, đủ ngắn để đứng cuối dòng: "15:00" là hôm nay, còn lại là "Ngày mai, 15:00". Trống khi chưa có ngày.
pub fn slot(t: &Task, today: Day) -> String {
    let day = t.plan.filter(|p| t.time.is_none() || *p != Plan::on(today)).map(|p| plan(p, today));
    [day, t.time.map(time)].into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// "Tháng 12". Tiếng Anh gọi tên từng tháng, nên mỗi tháng là một câu trong bảng dịch.
pub fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        vi!("Tháng 1"),
        vi!("Tháng 2"),
        vi!("Tháng 3"),
        vi!("Tháng 4"),
        vi!("Tháng 5"),
        vi!("Tháng 6"),
        vi!("Tháng 7"),
        vi!("Tháng 8"),
        vi!("Tháng 9"),
        vi!("Tháng 10"),
        vi!("Tháng 11"),
        vi!("Tháng 12"),
    ];
    t!(NAMES[(month.clamp(1, 12) - 1) as usize])
}

/// "Tháng 12", thêm năm khi khác năm nay.
pub fn month(year: i32, month: u32, today: Day) -> String {
    let name = month_name(month);
    if year == today.year() { name.into() } else { t!("{name}/{year}", name, year) }
}

/// Bỏ dấu và viết thường, để tìm "ngay mai" ra "Ngày mai".
pub fn fold(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).filter_map(unaccent).collect()
}

fn unaccent(c: char) -> Option<char> {
    Some(match c {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        'đ' => 'd',
        // dấu rời của chữ gõ kiểu tổ hợp
        '\u{0300}'..='\u{036f}' => return None,
        c => c,
    })
}

/// "0,8 GB", "466 MB".
pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1000.0 && u < 3 {
        v /= 1000.0;
        u += 1;
    }
    let text = if u == 0 || v >= 100.0 { format!("{v:.0}") } else { format!("{v:.1}") };
    let point = if english() { "." } else { "," };
    format!("{} {}", text.trim_end_matches(".0").replace('.', point), UNITS[u])
}

/// "1.240", dấu chấm ngăn hàng nghìn.
pub fn number(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(if english() { ',' } else { '.' });
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    #[test]
    fn a_saved_thing_is_named_by_its_day_and_time() {
        // 24/12/2026, 9:41, giờ Việt Nam.
        let c = Clock::new(1_798_080_060_000, 420).starting_at(4);
        let four = c.now - 5 * HOUR_MS - 41 * MINUTE_MS;
        assert_eq!(stamp(&c, four), "hôm nay, 04:00");
        assert_eq!(stamp(&c, four - DAY_MS), "hôm qua, 04:00");
        assert_eq!(stamp(&c, four - 3 * DAY_MS), "21/12, 04:00");
        // Hai giờ sáng nay vẫn là hôm nay theo lịch, dù ngày làm việc chưa sang.
        assert_eq!(stamp(&c, four - 2 * HOUR_MS), "hôm nay, 02:00");
    }

    #[test]
    fn money_keeps_small_sums_readable() {
        assert_eq!([dollars(0.027), dollars(0.0), dollars(1.5), dollars(12.0)], ["$0,027", "$0", "$1,5", "$12"]);
    }

    #[test]
    fn days_read_like_speech() {
        let today = d("2026-12-24");
        assert_eq!(day(d("2026-12-24"), today), "Hôm nay");
        assert_eq!(day(d("2026-12-30"), today), "30/12");
        assert_eq!(day(d("2027-01-02"), today), "2/1/2027");
        assert_eq!(plan(Plan::span(d("2026-12-24"), d("2026-12-27")), today), "24 – 27/12");
        assert_eq!(plan(Plan::span(d("2026-11-30"), d("2026-12-02")), today), "30/11 – 2/12");
    }

    #[test]
    fn a_step_says_its_day_only_when_it_is_not_today() {
        let today = d("2026-12-24");
        let step = |day, time| Task { plan: Some(Plan::on(d(day))), time, ..Task::default() };
        assert_eq!(slot(&step("2026-12-24", Some(900)), today), "15:00");
        assert_eq!(slot(&step("2026-12-25", Some(900)), today), "Ngày mai, 15:00");
        assert_eq!(slot(&step("2026-12-24", None), today), "Hôm nay");
        assert_eq!(slot(&Task::default(), today), "");
    }

    #[test]
    fn searching_ignores_accents_however_they_were_typed() {
        assert_eq!(fold("Đóng tiền NHÀ"), "dong tien nha");
        assert_eq!(fold("nha\u{0300}"), "nha");
    }

    #[test]
    fn numbers_use_vietnamese_separators() {
        assert_eq!(number(9000), "9.000");
        assert_eq!(number(-1234567), "-1.234.567");
        assert_eq!(bytes(466_000_000), "466 MB");
        assert_eq!(bytes(800_000_000), "800 MB");
        assert_eq!(bytes(5_000_000_000), "5 GB");
    }

    #[test]
    fn times_parse_and_print() {
        assert_eq!(parse_time("9:05"), Some(545));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!((time(545), hhmm(545)), ("9:05".into(), "09:05".into()));
    }
}
