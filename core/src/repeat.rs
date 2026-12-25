//! Kiểu lặp của Repeating task.

use crate::t;
use crate::model::{Every, Repeat};
use crate::time::*;
use chrono::Datelike;

impl Repeat {
    /// Lượt kế tiếp sau `day`.
    pub fn next(&self, day: Day) -> Day {
        let n = self.n.max(1);
        match self.every {
            Every::Day => add_days(day, n as i64),
            Every::Week if self.days.is_empty() => add_days(day, 7 * n as i64),
            Every::Week => {
                let today = weekday(day);
                let later = self.days.iter().copied().filter(|d| *d > today && *d < 7).min();
                match later {
                    Some(d) => add_days(day, (d - today) as i64),
                    None => {
                        let first = self.days.iter().copied().filter(|d| *d < 7).min().unwrap_or(today);
                        add_days(week_start(day, false), 7 * n as i64 + first as i64)
                    }
                }
            }
            Every::Month => self.anchored(add_months(day, n as i32)),
            Every::Year => self.anchored(add_months(day, 12 * n as i32)),
        }
    }

    fn anchored(&self, day: Day) -> Day {
        match self.anchor {
            Some(d) => clamp_day(day.year(), day.month(), d as u32),
            None => day,
        }
    }

    /// Lượt gần nhất không muộn hơn `today`, tính từ lượt `day`. Bị lỡ nhiều lượt thì chỉ còn một.
    pub fn latest(&self, day: Day, today: Day) -> Day {
        let mut at = day;
        loop {
            let next = self.next(at);
            if next > today || next <= at {
                return at;
            }
            at = next;
        }
    }

    pub fn label(&self) -> String {
        let unit = match self.every {
            Every::Day => t!("ngày"),
            Every::Week => t!("tuần"),
            Every::Month => t!("tháng"),
            Every::Year => t!("năm"),
        };
        let base = if self.n > 1 { t!("mỗi {} {unit}", self.n, unit) } else { t!("mỗi {unit}", unit) };
        if self.every != Every::Week || self.days.is_empty() {
            return base;
        }
        let mut days = self.days.clone();
        days.sort_unstable();
        let names: Vec<_> = days.iter().map(|d| crate::fmt::weekday_short(*d)).collect();
        format!("{base}, {}", names.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    #[test]
    fn a_month_end_does_not_drift() {
        let r = Repeat { anchor: Some(31), ..Repeat::every(Every::Month) };
        let feb = r.next(d("2027-01-31"));
        assert_eq!(feb, d("2027-02-28"));
        assert_eq!(r.next(feb), d("2027-03-31"));
    }

    #[test]
    fn chosen_weekdays_come_in_order() {
        let r = Repeat { days: vec![0, 2, 4], ..Repeat::every(Every::Week) };
        assert_eq!(r.next(d("2026-12-21")), d("2026-12-23"));
        assert_eq!(r.next(d("2026-12-25")), d("2026-12-28"));
        let two = Repeat { n: 2, ..r };
        assert_eq!(two.next(d("2026-12-25")), d("2027-01-04"));
    }

    #[test]
    fn missed_turns_collapse_into_one() {
        let r = Repeat::every(Every::Week);
        assert_eq!(r.latest(d("2026-12-01"), d("2026-12-24")), d("2026-12-22"));
        assert_eq!(r.latest(d("2026-12-23"), d("2026-12-24")), d("2026-12-23"));
    }
}
