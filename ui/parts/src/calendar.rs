//! Phần tính toán của bộ chọn ngày: ô lịch, ngày gợi ý, chữ của giờ và lời nhắc.

use blitz_core::{t, vi};
use blitz_core::time::{add_days, days_in_month, weekday};
use blitz_core::{Day, Minute, Plan, Remind};
use chrono::Datelike;

pub const WEEK: [&str; 7] = [vi!("T2"), vi!("T3"), vi!("T4"), vi!("T5"), vi!("T6"), vi!("T7"), vi!("CN")];
const NAMES: [&str; 7] = [vi!("Thứ hai"), vi!("Thứ ba"), vi!("Thứ tư"), vi!("Thứ năm"), vi!("Thứ sáu"), vi!("Thứ bảy"), vi!("Chủ nhật")];

/// "24/12"
pub fn dm(d: Day) -> String {
    format!("{}/{}", d.day(), d.month())
}

/// "9:00"
pub fn hm(m: Minute) -> String {
    format!("{}:{:02}", m / 60, m % 60)
}

/// "Thứ năm, 24/12"
pub fn long(d: Day) -> String {
    format!("{}, {}", t!(NAMES[weekday(d) as usize]), dm(d))
}

/// "24 – 27/12"
pub fn span(p: Plan) -> String {
    let same = (p.start.year(), p.start.month()) == (p.end.year(), p.end.month());
    format!("{} – {}", if same { p.start.day().to_string() } else { dm(p.start) }, dm(p.end))
}

pub fn first_of(d: Day) -> Day {
    d.with_day(1).unwrap_or(d)
}

/// Các ngày trên tờ lịch của một tháng, đủ tuần, bắt đầu từ thứ Hai.
pub fn sheet(first: Day) -> Vec<Day> {
    let lead = weekday(first) as i64;
    let cells = (lead as u32 + days_in_month(first.year(), first.month())).div_ceil(7) * 7;
    (0..cells as i64).map(|i| add_days(first, i - lead)).collect()
}

/// Nút chọn nhanh. Cuối tuần là thứ Bảy và Chủ nhật sắp tới; đang là thứ Bảy thì tính từ hôm nay.
pub fn quick(today: Day) -> [(&'static str, Option<Plan>); 5] {
    let wd = weekday(today) as i64;
    let day = |n| Some(Plan::on(add_days(today, n)));
    let sat = add_days(today, if wd == 6 { 6 } else { 5 - wd });
    [
        (t!("Hôm nay"), day(0)),
        (t!("Ngày mai"), day(1)),
        (t!("Cuối tuần"), Some(Plan::span(sat, add_days(sat, 1)))),
        (t!("Thứ hai"), day(7 - wd)),
        (t!("Không ngày"), None),
    ]
}

/// Nút chọn nhanh của hạn chót.
pub fn quick_due(today: Day) -> [(&'static str, Day); 4] {
    let last = days_in_month(today.year(), today.month()) as i64 - today.day() as i64;
    [
        (t!("Hôm nay"), today),
        (t!("Ngày mai"), add_days(today, 1)),
        (t!("Chủ nhật"), add_days(today, 6 - weekday(today) as i64)),
        (t!("Cuối tháng"), add_days(today, last)),
    ]
}

/// "9:00 – 10:30"
pub fn clock(time: Minute, until: Option<Minute>) -> String {
    until.map_or(hm(time), |until| format!("{} – {}", hm(time), hm(until)))
}

/// Các lời nhắc để chọn, thêm lời nhắc đang có nếu nó là số khác.
pub fn reminds(now: Option<Remind>) -> Vec<Option<Remind>> {
    let mut list = vec![None, Some(Remind::Before(0)), Some(Remind::Before(10)), Some(Remind::Before(30)), Some(Remind::Before(60)), Some(Remind::Off)];
    if !list.contains(&now) {
        list.insert(list.len() - 1, now);
    }
    list
}

pub fn remind_say(r: Option<Remind>) -> String {
    match r {
        None => t!("Như cài đặt").into(),
        Some(Remind::Off) => t!("Không nhắc").into(),
        Some(Remind::Before(0)) => t!("Đúng giờ").into(),
        Some(Remind::Before(n)) if n % 60 == 0 => t!("{} tiếng trước", n / 60),
        Some(Remind::Before(n)) => t!("{n} phút trước", n),
    }
}

/// Các lời nhắc của đếm ngày, thêm lời nhắc đang có nếu nó là số khác.
pub fn aheads(now: Option<u16>) -> Vec<Option<u16>> {
    let mut list = vec![None, Some(0), Some(1), Some(3), Some(7)];
    if !list.contains(&now) {
        list.push(now);
        list.sort_unstable();
    }
    list
}

pub fn ahead_say(ahead: Option<u16>) -> String {
    match ahead {
        None => t!("Không nhắc").into(),
        Some(0) => t!("Đúng ngày").into(),
        Some(n) => t!("Trước {n} ngày", n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Day {
        Day::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn a_month_sheet_is_whole_weeks_from_monday() {
        let dec = sheet(d(2026, 12, 1));
        assert_eq!((dec[0], dec[dec.len() - 1], dec.len()), (d(2026, 11, 30), d(2027, 1, 3), 35));
        // Tháng 2/2027 bắt đầu đúng thứ Hai và vừa bốn tuần.
        assert_eq!(sheet(d(2027, 2, 1)).len(), 28);
    }

    #[test]
    fn quick_picks_follow_the_day_of_the_week() {
        let plans = |t| quick(t).map(|q| q.1);
        let wed = plans(d(2026, 12, 23));
        assert_eq!(wed[2], Some(Plan::span(d(2026, 12, 26), d(2026, 12, 27))));
        assert_eq!(wed[3], Some(Plan::on(d(2026, 12, 28))));
        assert_eq!(plans(d(2026, 12, 26))[2], wed[2]);
        assert_eq!(plans(d(2026, 12, 27))[2], Some(Plan::span(d(2027, 1, 2), d(2027, 1, 3))));
        assert_eq!(plans(d(2026, 12, 28))[3], Some(Plan::on(d(2027, 1, 4))));
    }

    #[test]
    fn quick_deadlines_stay_in_this_week_and_this_month() {
        let days = |t| quick_due(t).map(|q| q.1);
        assert_eq!(days(d(2026, 12, 23)), [d(2026, 12, 23), d(2026, 12, 24), d(2026, 12, 27), d(2026, 12, 31)]);
        assert_eq!(days(d(2027, 2, 28))[2..], [d(2027, 2, 28), d(2027, 2, 28)]);
    }

    #[test]
    fn a_reminder_of_another_length_keeps_its_own_row() {
        assert_eq!(reminds(Some(Remind::Before(10))).len(), 6);
        let own = reminds(Some(Remind::Before(45)));
        assert_eq!(own.iter().map(|r| remind_say(*r)).collect::<Vec<_>>()[5..], ["45 phút trước", "Không nhắc"]);
        assert_eq!(remind_say(Some(Remind::Before(120))), "2 tiếng trước");
    }

    #[test]
    fn a_countdown_can_ring_days_ahead() {
        let say = |now| aheads(now).into_iter().map(ahead_say).collect::<Vec<_>>();
        assert_eq!(say(Some(1)), ["Không nhắc", "Đúng ngày", "Trước 1 ngày", "Trước 3 ngày", "Trước 7 ngày"]);
        assert_eq!(say(Some(5))[4], "Trước 5 ngày");
    }

    #[test]
    fn spans_name_the_month_once_when_they_can() {
        assert_eq!(span(Plan::span(d(2026, 12, 24), d(2026, 12, 27))), "24 – 27/12");
        assert_eq!(span(Plan::span(d(2026, 12, 30), d(2027, 1, 2))), "30/12 – 2/1");
        assert_eq!(long(d(2026, 12, 27)), "Chủ nhật, 27/12");
    }
}
