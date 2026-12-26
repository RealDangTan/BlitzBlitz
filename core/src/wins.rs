//! Thành tích: 24 dấu mốc và 4 bí mật, theo mục 3.10 và 5.9 của docs/game-nuoi-thu.md.
//!
//! Mọi thứ đếm lại được từ việc thật đã ghi, nên việc xong từ trước khi có thành tích cũng tính. Đủ điều kiện thì thành
//! một bản ghi [`Win`] và giữ mãi.

use crate::data::Data;
use crate::habits;
use crate::lunar::Lunar;
use crate::model::*;
use crate::progress::{self, Why};
use crate::rules::{PICKS_A_DAY, WINS_BY_WIDTH};
use crate::time::{Clock, Day, days_between};
use crate::today::completion_id;
use crate::vi;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Mã là thứ được cất trong dữ liệu, nên không đổi mã đã phát hành.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Medal {
    pub code: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub hue: Hue,
    /// Cần làm gì để đạt.
    pub need: &'static str,
    /// Món trên đảo mà nó mở ra. Bí mật thì không mở món nào.
    pub gift: &'static str,
    /// Chỉ thành tích bí mật mới có: lời gợi khi chưa đạt.
    pub hint: &'static str,
}

impl Medal {
    pub fn is_secret(&self) -> bool {
        !self.hint.is_empty()
    }
}

const fn medal(code: &'static str, name: &'static str, icon: &'static str, hue: Hue, need: &'static str, gift: &'static str) -> Medal {
    Medal { code, name, icon, hue, need, gift, hint: "" }
}

const fn secret(code: &'static str, name: &'static str, icon: &'static str, hue: Hue, need: &'static str, hint: &'static str) -> Medal {
    Medal { code, name, icon, hue, need, gift: "", hint }
}

pub const MEDALS: [Medal; 28] = [
    medal("viec-dau", vi!("Việc đầu tiên"), "check", Hue::Mint, vi!("Xong 1 task"), vi!("Khăn đỏ")),
    medal("habit-dau", vi!("Ngày đầu tiên"), "sprout", Hue::Sky, vi!("Ghi 1 habit"), vi!("Vòng lá")),
    medal("du-ba-pick", vi!("Đúng ba việc"), "list-checks", Hue::Coral, vi!("Xong cả 3 việc đã chọn cho một ngày"), vi!("Bảng ba vạch")),
    medal("gio-10", vi!("Mười giờ"), "clock", Hue::Grape, vi!("Đủ 400 XP"), vi!("Nơ vàng")),
    medal("ca-ngay", vi!("Trọn một ngày"), "sun", Hue::Yellow, vi!("Xong 1 việc cả ngày"), vi!("Bếp lửa")),
    medal("habit-10", vi!("Mười ngày"), "flame", Hue::Coral, vi!("Một habit có 10 ngày làm"), vi!("Chậu cây con")),
    medal("habit-30", vi!("Ba mươi ngày"), "calendar-heart", Hue::Pink, vi!("Một habit có 30 ngày làm"), vi!("Cây đã lớn")),
    medal("habit-100", vi!("Một trăm ngày"), "gem", Hue::Sky, vi!("Một habit có 100 ngày làm"), vi!("Trứng có nét Dấu chân hoa")),
    medal("project-1", vi!("Khép lại"), "package", Hue::Mint, vi!("Khép 1 project"), vi!("Kệ kỷ vật")),
    medal("viec-lon-10", vi!("Mười việc lớn"), "mountain", Hue::Coral, vi!("Xong 10 việc từ nửa ngày trở lên"), vi!("Trứng có nét Mắt hai màu")),
    medal("du-loai", vi!("Đủ cỡ"), "ruler", Hue::Sky, vi!("Trong 7 ngày, xong đủ bốn mức Effort"), vi!("Khăn bốn màu")),
    medal("gio-50", vi!("Năm mươi giờ"), "hourglass", Hue::Grape, vi!("Đủ 2.000 XP"), vi!("Trứng có nét Má hồng")),
    medal("habit-365", vi!("Một năm"), "tree-deciduous", Hue::Mint, vi!("Một habit có 365 ngày làm"), vi!("Cây cổ thụ")),
    medal("thanh-nep", vi!("Không cần nghĩ"), "leaf", Hue::Mint, vi!("Có một habit đã thành nếp"), vi!("Mũ rơm")),
    medal("project-5", vi!("Người làm xong"), "trophy", Hue::Yellow, vi!("Khép 5 project"), vi!("Trứng có nét Bóng bảy màu")),
    medal("don-10", vi!("Nhẹ tay"), "broom", Hue::Pink, vi!("Quyết xong 10 việc để lâu, cách nào cũng tính"), vi!("Chổi tre")),
    medal("nhin-lai-4", vi!("Nhìn lại"), "eye", Hue::Sky, vi!("Xong 4 lần nhìn lại tuần"), vi!("Gương nước")),
    medal("tro-lai", vi!("Mừng bạn về"), "house", Hue::Coral, vi!("Xong một việc sau khi nghỉ từ 3 ngày"), vi!("Đèn đợi ở bến")),
    medal("hu-dau", vi!("Hứa là làm"), "gift", Hue::Pink, vi!("Nhận món đầu tiên từ hũ quà"), vi!("Hộp quà nhỏ")),
    medal("level-10", "Level 10", "star", Hue::Yellow, vi!("Tới Level 10"), vi!("Trứng có nét Sáng đêm")),
    medal("viec-lon-50", vi!("Năm mươi việc lớn"), "crown", Hue::Yellow, vi!("Xong 50 việc từ nửa ngày trở lên"), vi!("Cổng đá")),
    medal("gio-200", vi!("Hai trăm giờ"), "rocket", Hue::Grape, vi!("Đủ 8.000 XP"), vi!("Cối xay gió")),
    medal("gio-500", vi!("Năm trăm giờ"), "medal", Hue::Coral, vi!("Đủ 20.000 XP"), vi!("Trứng có nét Lấp lánh")),
    medal("gio-1000", vi!("Một nghìn giờ"), "award", Hue::Yellow, vi!("Đủ 40.000 XP"), vi!("Tượng Zét")),
    secret(HELLO, vi!("Bạn thân của Zét"), "hand-heart", Hue::Pink, vi!("Chào Zét 5 lần liền"), vi!("Zét thích được chào.")),
    secret(COVERS, vi!("Mỗi ngày một bìa"), "image", Hue::Grape, vi!("Đổi ảnh bìa 5 lần liền"), vi!("Ảnh bìa đổi được nhiều lần lắm.")),
    secret("egg-board", vi!("Nét vẽ giấu"), "brush", Hue::Sky, vi!("Vẽ 100 nét trên một board"), vi!("Board cũng biết giữ bí mật.")),
    secret("egg-tet", vi!("Đúng ngày đó"), "party-popper", Hue::Coral, vi!("Mở app đúng mùng 1 Tết"), vi!("Có một ngày trong năm app hơi khác.")),
];

/// Hai bí mật mà chỉ giao diện mới thấy được: chào Zét, và đổi ảnh bìa, mỗi thứ [`IN_A_ROW`] lần liền.
pub const HELLO: &str = "chao-zet";
pub const COVERS: &str = "egg-bia";
pub const IN_A_ROW: u32 = 5;

/// Theo tổng XP: mã và số XP cần có. Level 10 cần 9.000 XP.
const BY_XP: [(&str, i64); 6] = [("gio-10", 400), ("gio-50", 2_000), ("gio-200", 8_000), ("level-10", 9_000), ("gio-500", 20_000), ("gio-1000", 40_000)];
const BIG_TASKS: [(&str, usize); 2] = [("viec-lon-10", 10), ("viec-lon-50", 50)];
const HABIT_DAYS: [(&str, usize); 4] = [("habit-10", 10), ("habit-30", 30), ("habit-100", 100), ("habit-365", 365)];
const PROJECTS: [(&str, usize); 2] = [("project-1", 1), ("project-5", 5)];
const COLD_TASKS: usize = 10;
const ALL_SIZES_WITHIN: i64 = 7;
const STROKES: usize = 100;

pub fn find(code: &str) -> Option<&'static Medal> {
    MEDALS.iter().find(|m| m.code == code)
}

/// Những thành tích vừa đủ điều kiện mà chưa được ghi, kèm ngày đạt.
///
/// "Nhìn lại" chưa tính được, vì app chưa có Weekly review.
pub(crate) fn fresh(data: &Data, clock: &Clock) -> Vec<(&'static str, Day)> {
    let lacks = |code: &str| !data.wins.contains_key(code);
    let any = |all: &[(&str, usize)]| all.iter().any(|(code, _)| lacks(code));
    let mut out: Vec<(&'static str, Option<Day>)> = vec![];

    let gains = progress::gains(data);
    let tasks = || gains.iter().filter(|g| matches!(g.2, Why::Effort(_))).map(|g| g.0);
    out.push(("viec-dau", tasks().next().map(|c| c.day)));
    out.push(("ca-ngay", tasks().find(|c| c.effort == Effort::FullDay).map(|c| c.day)));
    let big: Vec<Day> = tasks().filter(|c| c.effort >= Effort::HalfDay).map(|c| c.day).collect();
    out.extend(BIG_TASKS.map(|(code, n)| (code, big.get(n - 1).copied())));
    out.push(("du-loai", all_sizes(tasks())));
    out.push(("tro-lai", gains.iter().find(|g| g.2 == Why::WelcomeBack).map(|g| g.0.day)));
    let (mut xp, mut left) = (0, BY_XP.iter().peekable());
    for (c, more, _) in &gains {
        xp += more;
        while let Some((code, _)) = left.next_if(|(_, need)| xp >= *need) {
            out.push((*code, Some(c.day)));
        }
    }

    if lacks("habit-dau") {
        out.push(("habit-dau", data.completions.values().filter(|c| c.what == Did::Habit && !c.sample).map(|c| c.day).min()));
    }
    if any(&HABIT_DAYS) {
        let full: Vec<Vec<Day>> = data.habits.values().map(|h| habits::full_days(data, h, clock.today()).into_iter().collect()).collect();
        out.extend(HABIT_DAYS.map(|(code, n)| (code, full.iter().filter_map(|days| days.get(n - 1).copied()).min())));
    }
    if lacks("du-ba-pick") {
        out.push(("du-ba-pick", three_picks(data)));
    }
    out.push(("thanh-nep", data.habits.values().filter_map(|h| h.settled).min()));
    let mut closed: Vec<Day> = data.projects.values().filter_map(|p| p.closed).collect();
    closed.sort();
    out.extend(PROJECTS.map(|(code, n)| (code, closed.get(n - 1).copied())));
    let mut cold: Vec<Day> = data.asked.values().filter(|a| a.kind == AskKind::Cold && !a.skipped).map(|a| a.day).collect();
    cold.sort();
    out.push(("don-10", cold.get(COLD_TASKS - 1).copied()));
    out.push(("hu-dau", data.jars.values().filter_map(|j| j.got).min().map(|at| clock.day_of(at))));

    if lacks("egg-board") {
        let mut strokes: BTreeMap<&str, usize> = BTreeMap::new();
        for x in data.board_items.values().filter(|x| x.kind == ItemKind::Ink) {
            *strokes.entry(&x.board).or_default() += 1;
        }
        out.push(("egg-board", strokes.values().any(|n| *n >= STROKES).then(|| clock.today())));
    }
    let moon = Lunar::of(clock.today());
    out.push(("egg-tet", ((moon.month, moon.day, moon.leap) == (1, 1, false)).then(|| clock.today())));

    out.into_iter().filter_map(|(code, day)| Some((code, day?))).filter(|(code, _)| lacks(code)).collect()
}

/// Ngày đầu tiên mà trong bảy ngày vừa qua đã xong đủ bốn mức Effort.
fn all_sizes<'a>(tasks: impl Iterator<Item = &'a Completion>) -> Option<Day> {
    let mut last: BTreeMap<Effort, Day> = BTreeMap::new();
    for c in tasks {
        last.insert(c.effort, c.day);
        if last.len() == Effort::ALL.len() && last.values().all(|d| days_between(*d, c.day).abs() < ALL_SIZES_WITHIN) {
            return Some(c.day);
        }
    }
    None
}

/// Ngày đầu tiên chọn đủ ba việc trọng tâm và xong cả ba trong chính ngày đó.
fn three_picks(data: &Data) -> Option<Day> {
    let mut days: BTreeMap<Day, (usize, usize)> = BTreeMap::new();
    for p in data.picks.values() {
        let done = data.completions.get(&completion_id(&p.task)).is_some_and(|c| c.day == p.day && !c.sample);
        let (picked, finished) = days.entry(p.day).or_default();
        *picked += 1;
        *finished += usize::from(done);
    }
    days.into_iter().find(|(_, (picked, finished))| *picked >= PICKS_A_DAY && picked == finished).map(|(day, _)| day)
}

/// Mọi thành tích đã đạt, mới nhất trước. Mã mà bản app này không biết thì bỏ qua.
pub fn got(data: &Data) -> Vec<(&'static Medal, &Win)> {
    let mut all: Vec<(&Medal, &Win)> = data.wins.values().filter_map(|w| Some((find(&w.id)?, w))).collect();
    all.sort_by_key(|(_, w)| Reverse((w.day, w.created, w.id.clone())));
    all
}

/// Khối Thành tích rộng `span` cột thì khoe được mấy cái.
pub fn room(span: u8) -> usize {
    WINS_BY_WIDTH[usize::from(span.clamp(1, 3)) - 1]
}

/// Những cái khoe trên Main khi có `room` chỗ: cái người dùng đã chọn trước, còn chỗ thì thêm cái mới nhất mà họ chưa nói
/// gì.
pub fn shelf(data: &Data, room: usize) -> Vec<&'static Medal> {
    let all = got(data);
    let picked = all.iter().filter(|(_, w)| w.main == Some(true)).take(room);
    let left = room - picked.clone().count();
    let fresh = all.iter().filter(|(_, w)| w.main.is_none()).take(left);
    let shown: Vec<Id> = picked.chain(fresh).map(|(_, w)| w.id.clone()).collect();
    all.iter().filter(|(_, w)| shown.contains(&w.id)).map(|(m, _)| *m).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::Level;

    #[test]
    fn every_code_is_used_once_and_every_medal_says_what_it_takes() {
        let codes: std::collections::BTreeSet<_> = MEDALS.iter().map(|m| m.code).collect();
        assert_eq!(codes.len(), MEDALS.len());
        assert_eq!(MEDALS.iter().filter(|m| m.is_secret()).count(), 4);
        for m in &MEDALS {
            assert!(!m.need.is_empty() && m.gift.is_empty() == m.is_secret(), "{}", m.code);
        }
        let counted = BY_XP.iter().map(|x| x.0).chain(BIG_TASKS.iter().chain(&HABIT_DAYS).chain(&PROJECTS).map(|x| x.0));
        assert!(counted.into_iter().all(|code| find(code).is_some()));
    }

    #[test]
    fn level_ten_starts_at_the_xp_written_here() {
        let need = BY_XP.iter().find(|x| x.0 == "level-10").unwrap().1;
        assert_eq!((Level::of(need - 1).level, Level::of(need).level), (9, 10));
        assert!(BY_XP.windows(2).all(|w| w[0].1 < w[1].1), "phải xếp từ ít tới nhiều");
    }
}
