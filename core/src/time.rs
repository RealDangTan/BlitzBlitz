//! Ngày, giờ và mốc "ngày mới bắt đầu lúc mấy giờ".
//!
//! `core` không tự đọc đồng hồ. Bên gọi đưa vào một [`Clock`], nhờ vậy mọi luật đều thử được
//! với một thời điểm cố định và chạy giống nhau trên PC, điện thoại và trong trình duyệt.

use chrono::{DateTime, Datelike, Days, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};

/// Một ngày theo lịch của người dùng.
pub type Day = NaiveDate;
/// Mili giây từ 1970, giờ UTC.
pub type Millis = i64;
/// Phút trong ngày, 0 tới 1439. Giờ kết thúc được phép bằng 1440 (nửa đêm).
pub type Minute = u16;

pub const MINUTE_MS: i64 = 60_000;
pub const HOUR_MS: i64 = 60 * MINUTE_MS;
pub const DAY_MS: i64 = 24 * HOUR_MS;

/// Từ giờ này trở đi, nói một giờ trước [`NIGHT_ENDS`] là nói đêm nay, tức là ngày lịch kế tiếp.
const NIGHT_FROM: Minute = 18 * 60;
const NIGHT_ENDS: Minute = 4 * 60;

/// Bây giờ là lúc nào, ở múi giờ nào, và ngày mới bắt đầu lúc mấy giờ.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    pub now: Millis,
    /// Số phút lệch so với UTC, Việt Nam là 420.
    pub tz: i32,
    /// Giờ bắt đầu ngày mới. App đặt theo [`crate::model::Prefs::day_start`], mặc định là nửa đêm.
    pub day_start: u8,
}

impl Clock {
    /// Chưa biết cài đặt của người dùng thì lấy mốc 4 giờ sáng. App luôn gọi tiếp [`Clock::starting_at`]; các test giữ
    /// mốc này để thử luôn phần sau nửa đêm.
    pub fn new(now: Millis, tz: i32) -> Self {
        Self { now, tz, day_start: 4 }
    }

    pub fn starting_at(mut self, hour: u8) -> Self {
        self.day_start = hour.min(12);
        self
    }

    /// Ngày của một thời điểm, tính theo mốc bắt đầu ngày. Mốc là 4 giờ thì hai giờ sáng vẫn là hôm trước.
    pub fn day_of(&self, at: Millis) -> Day {
        day_at(at, self.tz, self.day_start)
    }

    pub fn today(&self) -> Day {
        self.day_of(self.now)
    }

    /// Phút trong ngày theo đồng hồ treo tường.
    pub fn minute(&self) -> Minute {
        let t = local(self.now, self.tz);
        (t.hour() * 60 + t.minute()) as Minute
    }

    /// Ngày theo lịch treo tường, không tính mốc bắt đầu ngày. Dùng cho nhắc giờ.
    pub fn wall_day(&self) -> Day {
        local(self.now, self.tz).date_naive()
    }

    /// Thời điểm ứng với một ngày và một phút theo đồng hồ treo tường.
    pub fn at(&self, day: Day, minute: Minute) -> Millis {
        let midnight = day.and_hms_opt(0, 0, 0).expect("nửa đêm luôn có").and_utc();
        midnight.timestamp_millis() + minute as i64 * MINUTE_MS - self.tz as i64 * MINUTE_MS
    }

    /// Ngày gần nhất mà giờ này còn ở phía trước: hôm nay, hoặc ngày mai khi giờ đã qua.
    pub fn next_day(&self, minute: Minute) -> Day {
        let day = self.wall_day();
        if self.at(day, minute) > self.now { day } else { add_days(day, 1) }
    }

    /// Ngày lịch thật để ghi cho một việc có giờ đang được xếp vào `day`. "Hôm nay" của app kéo dài qua nửa đêm tới mốc
    /// ngày mới, còn giờ nhắc tính theo lịch. Nên giữa hai bên, "hôm nay 00:15" hay "hôm nay 9:00" nói lúc 00:12 phải là
    /// ngày lịch kế tiếp, không thì nó nằm trong quá khứ và không bao giờ nhắc. Tối đến mà nói "hôm nay 0:10" thì cũng
    /// vậy, dù ngày mới bắt đầu đúng nửa đêm. Ngày khác "hôm nay" thì giữ nguyên.
    pub fn day_for(&self, day: Day, minute: Minute) -> Day {
        let after_midnight = minute < self.day_start as Minute * 60 || self.wall_day() > day;
        let tonight = minute < NIGHT_ENDS && self.minute() >= NIGHT_FROM;
        let passed = self.at(day, minute) <= self.now;
        if day == self.today() && (after_midnight || tonight) && passed { add_days(day, 1) } else { day }
    }

    /// Lúc ngày `day` bắt đầu, theo mốc của người dùng.
    pub fn start_of(&self, day: Day) -> Millis {
        self.at(day, self.day_start as Minute * 60)
    }
}

fn local(at: Millis, tz: i32) -> DateTime<chrono::Utc> {
    DateTime::from_timestamp_millis(at + tz as i64 * MINUTE_MS).unwrap_or_default()
}

pub fn day_at(at: Millis, tz: i32, day_start: u8) -> Day {
    local(at - day_start as i64 * HOUR_MS, tz).date_naive()
}

pub fn add_days(day: Day, n: i64) -> Day {
    let moved = if n >= 0 {
        day.checked_add_days(Days::new(n as u64))
    } else {
        day.checked_sub_days(Days::new(n.unsigned_abs()))
    };
    moved.unwrap_or(day)
}

/// `b - a`, tính bằng ngày.
pub fn days_between(a: Day, b: Day) -> i64 {
    (b - a).num_days()
}

/// Cộng tháng. Ngày 31 sang tháng ngắn thì lấy ngày cuối tháng đó.
pub fn add_months(day: Day, n: i32) -> Day {
    let months = day.year() * 12 + day.month0() as i32 + n;
    let (y, m) = (months.div_euclid(12), months.rem_euclid(12) as u32 + 1);
    clamp_day(y, m, day.day())
}

pub fn clamp_day(year: i32, month: u32, day: u32) -> Day {
    (1..=day.min(31))
        .rev()
        .find_map(|d| NaiveDate::from_ymd_opt(year, month, d))
        .expect("tháng nào cũng có ngày 1")
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    clamp_day(year, month, 31).day()
}

/// Thứ trong tuần, thứ Hai là 0.
pub fn weekday(day: Day) -> u8 {
    day.weekday().num_days_from_monday() as u8
}

/// Ngày đầu tuần chứa `day`.
pub fn week_start(day: Day, sunday_first: bool) -> Day {
    let back = if sunday_first { (weekday(day) + 1) % 7 } else { weekday(day) };
    add_days(day, -(back as i64))
}

/// Giờ bắt đầu và giờ kết thúc của một việc.
pub type Hours = (Option<Minute>, Option<Minute>);

/// Đổi giờ từ `was` sang `to`. Không nói gì về giờ kết thúc thì giữ nguyên độ dài, nhưng không qua nửa đêm.
/// Giờ kết thúc không sau giờ bắt đầu nghĩa là không có giờ kết thúc.
pub fn retime(was: Hours, to: Hours) -> Hours {
    let (Some(start), until) = to else { return (None, None) };
    let kept = was.0.zip(was.1).map(|(from, until)| (start + until.saturating_sub(from)).min(1440));
    (Some(start), until.or(kept).filter(|until| *until > start))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    #[test]
    fn two_in_the_morning_is_still_yesterday() {
        let c = Clock::new(0, 420);
        let two = c.at(d("2026-12-26"), 120);
        assert_eq!(c.day_of(two), d("2026-12-25"));
        assert_eq!(c.day_of(c.at(d("2026-12-26"), 240)), d("2026-12-26"));
    }

    #[test]
    fn a_time_alone_means_the_next_time_the_clock_shows_it() {
        let morning = Clock::new(Clock::new(0, 420).at(d("2026-12-25"), 9 * 60), 420);
        assert_eq!(morning.next_day(15 * 60), d("2026-12-25"));
        assert_eq!(morning.next_day(8 * 60), d("2026-12-26"));
        assert_eq!(morning.next_day(9 * 60), d("2026-12-26"));
        // Một giờ sáng vẫn là hôm trước, nhưng 15:00 là chiều nay theo đồng hồ treo tường.
        let night = Clock::new(morning.at(d("2026-12-26"), 60), 420);
        assert_eq!((night.next_day(15 * 60), night.next_day(30)), (d("2026-12-26"), d("2026-12-27")));
    }

    #[test]
    fn a_day_that_starts_at_midnight_follows_the_calendar() {
        let at = |day: &str, minute| Clock::new(Clock::new(0, 420).at(d(day), minute), 420).starting_at(0);
        assert_eq!((at("2026-12-25", 1439).today(), at("2026-12-26", 0).today()), (d("2026-12-25"), d("2026-12-26")));
        // 1 giờ sáng: "hôm nay" là ngày trên lịch, giờ nào cũng giữ đúng ngày đó, kể cả giờ vừa qua.
        let night = at("2026-12-26", 60);
        for minute in [20, 90, 9 * 60, 23 * 60] {
            assert_eq!(night.day_for(d("2026-12-26"), minute), d("2026-12-26"));
        }
        // 23:50: "hôm nay 0:10" là hai mươi phút nữa, còn 9:00 và 23:30 thì đã qua.
        let late = at("2026-12-25", 23 * 60 + 50);
        let days = [10, 9 * 60, 23 * 60 + 30].map(|m| late.day_for(d("2026-12-25"), m));
        assert_eq!(days, [d("2026-12-26"), d("2026-12-25"), d("2026-12-25")]);
        // Giữa ngày thì 3 giờ sáng hôm nay là đã qua, không phải đêm nay.
        assert_eq!(at("2026-12-25", 10 * 60).day_for(d("2026-12-25"), 180), d("2026-12-25"));
    }

    #[test]
    fn months_clamp_to_their_last_day() {
        assert_eq!(add_months(d("2027-01-31"), 1), d("2027-02-28"));
        assert_eq!(add_months(d("2026-12-15"), 1), d("2027-01-15"));
        assert_eq!(add_months(d("2027-01-15"), -1), d("2026-12-15"));
    }

    #[test]
    fn weeks_start_on_monday_or_sunday() {
        assert_eq!(week_start(d("2026-12-24"), false), d("2026-12-21"));
        assert_eq!(week_start(d("2026-12-24"), true), d("2026-12-20"));
        assert_eq!(week_start(d("2026-12-20"), true), d("2026-12-20"));
    }

    #[test]
    fn the_end_follows_the_start_but_never_past_midnight() {
        let was = (Some(14 * 60), Some(15 * 60 + 30));
        assert_eq!(retime(was, (Some(16 * 60), None)), (Some(16 * 60), Some(17 * 60 + 30)));
        assert_eq!(retime(was, (Some(23 * 60), None)), (Some(23 * 60), Some(1440)));
        assert_eq!(retime(was, (Some(9 * 60), Some(10 * 60))), (Some(9 * 60), Some(10 * 60)));
        assert_eq!(retime(was, (Some(14 * 60), Some(14 * 60))), (Some(14 * 60), None));
        assert_eq!(retime((Some(14 * 60), None), (Some(16 * 60), None)), (Some(16 * 60), None));
        assert_eq!(retime(was, (None, None)), (None, None));
    }
}
