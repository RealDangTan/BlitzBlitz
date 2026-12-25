//! Âm lịch Việt Nam, theo thuật toán của Hồ Ngọc Đức: tháng bắt đầu ở ngày có trăng mới, tháng có Đông chí là tháng 11,
//! và năm có 13 tháng thì tháng đầu tiên không chứa trung khí là tháng nhuận. Mọi mốc tính theo giờ Việt Nam.

use crate::t;
use crate::time::{Day, clamp_day};
use chrono::Datelike;

const TZ: f64 = 7.0 / 24.0;
/// Độ dài trung bình của một tháng trăng.
const MONTH: f64 = 29.530588853;
/// Lần trăng mới số 0, tính bằng ngày Julius.
const FIRST_MOON: f64 = 2_415_021.076998695;
/// Ngày Julius trừ đi số ngày đếm từ đầu Công nguyên.
const JULIAN: i64 = 1_721_425;

/// Một ngày âm lịch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunar {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Tháng nhuận.
    pub leap: bool,
}

impl Lunar {
    /// Ngày âm lịch của một ngày dương lịch.
    pub fn of(day: Day) -> Lunar {
        let n = julian(day);
        let k = ((n as f64 - FIRST_MOON) / MONTH).floor() as i64;
        let start = [k + 1, k].map(month_start).into_iter().find(|s| *s <= n).unwrap_or(n);
        let this = winter(day.year());
        let (from, to, year) = if this >= start {
            (winter(day.year() - 1), this, day.year())
        } else {
            (this, winter(day.year() + 1), day.year() + 1)
        };
        // Tháng thứ mấy kể từ tháng 11 của năm trước.
        let nth = (start - from) / 29;
        let leap = leap_month(from, to);
        let month = (nth - leap.is_some_and(|at| nth >= at) as i64 + 10) % 12 + 1;
        Lunar {
            // Tháng 11 và Chạp vẫn thuộc năm trước.
            year: if month >= 11 && nth < 4 { year - 1 } else { year },
            month: month as u32,
            day: (n - start + 1) as u32,
            leap: leap == Some(nth),
        }
    }

    /// Ngày dương lịch. Năm đó không có tháng nhuận này thì lấy tháng thường cùng số, và tháng thiếu không có ngày 30 thì
    /// lấy ngày cuối tháng.
    pub fn solar(self) -> Day {
        let year = if self.month < 11 { self.year - 1 } else { self.year };
        let (from, to) = (winter(year), winter(year + 1));
        let nth = (self.month as i64 + 1) % 12;
        let after_leap = leap_month(from, to).is_some_and(|at| nth >= at || (self.leap && nth + 1 == at));
        let k = (0.5 + (from as f64 - FIRST_MOON) / MONTH).floor() as i64 + nth + after_leap as i64;
        let (start, next) = (month_start(k), month_start(k + 1));
        let n = start + (self.day.max(1) as i64 - 1).min(next - start - 1);
        Day::from_num_days_from_ce_opt((n - JULIAN) as i32).unwrap_or(Day::MAX)
    }

    /// "1/1 âm lịch", "15/6 nhuận âm lịch".
    pub fn label(&self) -> String {
        t!("{}/{}{} âm lịch", self.day, self.month, if self.leap { t!(" nhuận") } else { "" })
    }
}

fn julian(day: Day) -> i64 {
    day.num_days_from_ce() as i64 + JULIAN
}

/// Lúc trăng mới lần thứ `k`, giờ UTC.
fn new_moon(k: i64) -> f64 {
    let k = k as f64;
    let t = k / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let sin = |degrees: f64| degrees.to_radians().sin();
    let mean = 2_415_020.759_33 + 29.53058868 * k + 0.0001178 * t2 - 0.000000155 * t3
        + 0.00033 * sin(166.56 + 132.87 * t - 0.009173 * t2);
    // Góc của Mặt Trời, của Mặt Trăng, và khoảng cách của Mặt Trăng tới điểm nút.
    let sun = 359.2242 + 29.10535608 * k - 0.0000333 * t2 - 0.00000347 * t3;
    let moon = 306.0253 + 385.81691806 * k + 0.0107306 * t2 + 0.00001236 * t3;
    let node = 21.2964 + 390.67050646 * k - 0.0016528 * t2 - 0.00000239 * t3;
    let shift = (0.1734 - 0.000393 * t) * sin(sun) + 0.0021 * sin(2.0 * sun) - 0.4068 * sin(moon)
        + 0.0161 * sin(2.0 * moon)
        - 0.0004 * sin(3.0 * moon)
        + 0.0104 * sin(2.0 * node)
        - 0.0051 * sin(sun + moon)
        - 0.0074 * sin(sun - moon)
        + 0.0004 * sin(2.0 * node + sun)
        - 0.0004 * sin(2.0 * node - sun)
        - 0.0006 * sin(2.0 * node + moon)
        + 0.0010 * sin(2.0 * node - moon)
        + 0.0005 * sin(2.0 * moon + sun);
    let drift = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };
    mean + shift - drift
}

/// Ngày đầu của tháng trăng thứ `k`.
fn month_start(k: i64) -> i64 {
    (new_moon(k) + 0.5 + TZ).floor() as i64
}

/// Mặt Trời đang ở cung nào trong 12 cung, lúc ngày này bắt đầu. Tháng có hai đầu cùng một cung là tháng không có trung khí.
fn sun_part(n: i64) -> i64 {
    let t = (n as f64 - 0.5 - TZ - 2_451_545.0) / 36525.0;
    let t2 = t * t;
    let sin = |degrees: f64| degrees.to_radians().sin();
    let mean = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let degrees = 280.46645 + 36000.76983 * t + 0.0003032 * t2
        + (1.914600 - 0.004817 * t - 0.000014 * t2) * sin(mean)
        + (0.019993 - 0.000101 * t) * sin(2.0 * mean)
        + 0.000290 * sin(3.0 * mean);
    (degrees.rem_euclid(360.0) / 30.0).floor() as i64
}

/// Ngày đầu tháng 11 âm lịch của một năm: tháng chứa Đông chí.
fn winter(year: i32) -> i64 {
    let k = ((julian(clamp_day(year, 12, 31)) - 2_415_021) as f64 / MONTH).floor() as i64;
    let start = month_start(k);
    if sun_part(start) >= 9 { month_start(k - 1) } else { start }
}

/// Tháng nhuận là tháng thứ mấy kể từ tháng 11 ở `from`, khi từ đó tới tháng 11 sau ở `to` có 13 tháng.
fn leap_month(from: i64, to: i64) -> Option<i64> {
    if to - from <= 365 {
        return None;
    }
    let k = ((from as f64 - FIRST_MOON) / MONTH + 0.5).floor() as i64;
    let part = |i: i64| sun_part(month_start(k + i));
    (1..14).find(|i| part(*i) == part(i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::add_days;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn moon(day: u32, month: u32, year: i32) -> Lunar {
        Lunar { year, month, day, leap: false }
    }

    #[test]
    fn the_lunar_new_year_falls_on_the_known_days() {
        for (year, day) in [
            (1985, "1985-01-21"),
            (2007, "2007-02-17"),
            (2024, "2024-02-10"),
            (2025, "2025-01-29"),
            (2026, "2026-02-17"),
            (2027, "2027-02-06"),
            (2028, "2028-01-26"),
            (2030, "2030-02-02"),
        ] {
            assert_eq!(moon(1, 1, year).solar(), d(day));
            assert_eq!(Lunar::of(d(day)), moon(1, 1, year));
        }
    }

    #[test]
    fn mid_autumn_and_the_last_month_belong_to_the_right_year() {
        assert_eq!(moon(15, 8, 2026).solar(), d("2026-09-25"));
        assert_eq!(moon(15, 8, 2025).solar(), d("2025-10-06"));
        assert_eq!(Lunar::of(d("2026-12-24")), moon(16, 11, 2026));
        assert_eq!(Lunar::of(d("2027-02-05")), moon(29, 12, 2026));
    }

    #[test]
    fn a_leap_month_comes_after_its_own_month() {
        let leap = Lunar { leap: true, ..moon(1, 6, 2025) };
        assert_eq!(Lunar::of(d("2025-06-25")), moon(1, 6, 2025));
        assert_eq!(Lunar::of(d("2025-07-25")), leap);
        assert_eq!(leap.solar(), d("2025-07-25"));
        assert_eq!(Lunar::of(d("2025-08-23")), moon(1, 7, 2025));
        assert_eq!(leap.label(), "1/6 nhuận âm lịch");
    }

    #[test]
    fn a_date_that_a_year_does_not_have_takes_the_nearest_one() {
        // 2026 không nhuận, và tháng Chạp của năm đó chỉ có 29 ngày.
        assert_eq!(Lunar { leap: true, ..moon(1, 6, 2026) }.solar(), moon(1, 6, 2026).solar());
        assert_eq!(moon(30, 12, 2026).solar(), d("2027-02-05"));
    }

    #[test]
    fn every_day_reads_back_as_itself() {
        let mut before = Lunar::of(d("1989-12-31"));
        for n in 0..23_000 {
            let day = add_days(d("1990-01-01"), n);
            let l = Lunar::of(day);
            assert_eq!(l.solar(), day, "{l:?}");
            let next = l.day == before.day + 1 && (l.month, l.leap) == (before.month, before.leap);
            assert!(next || (l.day == 1 && before.day >= 29), "{before:?} rồi tới {l:?}");
            before = l;
        }
    }
}
