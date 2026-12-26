//! XP và Level, luôn tính lại từ các Completion.

use crate::t;
use crate::data::Data;
use crate::model::*;
use crate::rules::*;
use crate::time::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Level {
    pub level: i64,
    pub xp: i64,
    /// XP đã có trong Level này, và cần bao nhiêu để lên Level sau.
    pub into: i64,
    pub need: i64,
}

impl Level {
    pub fn of(xp: i64) -> Level {
        let mut level = 1;
        while Level::starts_at(level + 1) <= xp {
            level += 1;
        }
        let from = Level::starts_at(level);
        Level { level, xp, into: xp - from, need: Level::starts_at(level + 1) - from }
    }

    /// Tổng XP cần có để tới Level này.
    pub fn starts_at(level: i64) -> i64 {
        LEVEL_STEP * level * (level - 1)
    }

    /// Còn bao nhiêu XP nữa thì tới Level kia. Đã tới rồi thì là 0.
    pub fn left_to(&self, level: i64) -> i64 {
        (Level::starts_at(level) - self.xp).max(0)
    }
}

/// Vì sao có XP, để nói "+40 XP, vì 1 tiếng".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Effort(Effort),
    Habit,
    WelcomeBack,
}

impl Why {
    pub fn label(self) -> String {
        match self {
            Why::Effort(e) => t!("vì {}", e.label()),
            Why::Habit => t!("vì đã làm hôm nay").into(),
            Why::WelcomeBack => t!("mừng bạn quay lại").into(),
        }
    }
}

/// XP của từng Completion, theo thứ tự thời gian. Completion không có XP thì không có mặt.
pub fn gains(data: &Data) -> Vec<(&Completion, i64, Why)> {
    let mut all: Vec<&Completion> = data.completions.values().filter(|c| !c.sample).collect();
    all.sort_by_key(|c| (c.at, &c.id));
    let mut habit_days: BTreeSet<(&str, Day)> = BTreeSet::new();
    let (mut last_day, mut last_welcome): (Option<Day>, Option<Day>) = (None, None);
    let mut out = Vec::new();
    for c in all {
        match c.what {
            Did::Task => out.push((c, effort_xp(c.effort), Why::Effort(c.effort))),
            Did::Habit if habit_days.insert((&c.of, c.day)) && c.xp => out.push((c, XP_HABIT_DAY, Why::Habit)),
            _ => {}
        }
        let away = last_day.is_some_and(|d| days_between(d, c.day) > WELCOME_AFTER_DAYS);
        let rested = last_welcome.is_none_or(|d| days_between(d, c.day) >= WELCOME_EVERY_DAYS);
        if away && rested {
            out.push((c, XP_WELCOME_BACK, Why::WelcomeBack));
            last_welcome = Some(c.day);
        }
        last_day = last_day.max(Some(c.day));
    }
    out
}

pub fn xp(data: &Data) -> i64 {
    gains(data).iter().map(|g| g.1).sum()
}

pub fn level(data: &Data) -> Level {
    Level::of(xp(data))
}

/// XP mà một Completion đem lại, kèm từng lý do.
pub fn gain_of(data: &Data, completion: &str) -> Vec<(i64, Why)> {
    gains(data).into_iter().filter(|g| g.0.id == completion).map(|g| (g.1, g.2)).collect()
}

/// "Công sức đã bỏ ra" cho một Skill, cùng công thức với Level chung.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillProgress {
    pub level: Level,
    pub done: usize,
    /// Việc có Effort lớn nhất, mới nhất nếu bằng nhau.
    pub biggest: Option<Completion>,
    pub last: Option<Day>,
    pub outcomes: Vec<Outcome>,
}

pub fn skill(data: &Data, id: &str) -> SkillProgress {
    let done: Vec<&Completion> = data
        .completions
        .values()
        .filter(|c| c.what == Did::Task && !c.sample && c.skill.as_ref().is_some_and(|s| s.id == id))
        .collect();
    let outcomes = data
        .outcomes
        .values()
        .filter(|o| o.trashed.is_none() && o.completion.as_ref().is_some_and(|c| done.iter().any(|d| d.id == *c)))
        .cloned()
        .collect();
    SkillProgress {
        level: Level::of(done.iter().map(|c| effort_xp(c.effort)).sum()),
        done: done.len(),
        biggest: done.iter().max_by_key(|c| (c.effort, c.at)).map(|c| (*c).clone()),
        last: done.iter().map(|c| c.day).max(),
        outcomes,
    }
}

/// XP từng ngày, cho biểu đồ ở Main.
pub fn xp_by_day(data: &Data) -> BTreeMap<Day, i64> {
    let mut out = BTreeMap::new();
    for (c, xp, _) in gains(data) {
        *out.entry(c.day).or_default() += xp;
    }
    out
}

/// Một nhóm trong danh sách việc đã xong.
#[derive(Clone, Debug, PartialEq)]
pub struct DoneGroup {
    pub title: String,
    pub items: Vec<Completion>,
}

/// Việc đã xong gom theo tuần, mới nhất trước. Không gồm Sub-task và Habit.
pub fn done_by_week(data: &Data, clock: &Clock, sunday_first: bool) -> Vec<DoneGroup> {
    let today = clock.today();
    let this = week_start(today, sunday_first);
    let mut weeks: BTreeMap<Day, Vec<Completion>> = BTreeMap::new();
    for c in data.completions.values().filter(|c| c.what == Did::Task) {
        weeks.entry(week_start(c.day, sunday_first)).or_default().push(c.clone());
    }
    weeks
        .into_iter()
        .rev()
        .map(|(start, mut items)| {
            items.sort_by_key(|c| std::cmp::Reverse(c.at));
            let title = match days_between(start, this) {
                0 => t!("Tuần này").into(),
                7 => t!("Tuần trước").into(),
                _ => crate::fmt::plan(Plan::span(start, add_days(start, 6)), today),
            };
            DoneGroup { title, items }
        })
        .collect()
}

/// Việc đã xong gom theo Project, việc không thuộc Project nào thì theo Task folder khi đó.
pub fn done_by_project(data: &Data) -> Vec<DoneGroup> {
    let mut groups: BTreeMap<String, Vec<Completion>> = BTreeMap::new();
    for c in data.completions.values().filter(|c| c.what == Did::Task) {
        let name = c.project.as_ref().or(c.folder.as_ref()).map_or("Inbox", |t| &t.name);
        groups.entry(name.to_owned()).or_default().push(c.clone());
    }
    let mut out: Vec<_> = groups
        .into_iter()
        .map(|(title, mut items)| {
            items.sort_by_key(|c| std::cmp::Reverse(c.at));
            DoneGroup { title, items }
        })
        .collect();
    out.sort_by_key(|g| std::cmp::Reverse(g.items.first().map(|c| c.at)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn done(data: &mut Data, id: &str, what: Did, of: &str, day: &str, effort: Effort) {
        let day = d(day);
        let at = Clock::new(0, 420).at(day, 600);
        let c = Completion { id: id.into(), created: Some(at), what, of: of.into(), at, tz: 420, day, effort, ..Completion::default() };
        data.put(c.into());
    }

    #[test]
    fn levels_start_where_the_note_says() {
        for (xp, level) in [(0, 1), (199, 1), (200, 2), (1_999, 4), (2_000, 5), (8_999, 9), (9_000, 10)] {
            assert_eq!(Level::of(xp).level, level, "{xp} XP");
        }
        assert_eq!(Level::of(250), Level { level: 2, xp: 250, into: 50, need: 400 });
    }

    #[test]
    fn splitting_work_does_not_pay() {
        let mut whole = Data::default();
        done(&mut whole, "a", Did::Task, "t", "2026-12-24", Effort::FullDay);
        let mut split = Data::default();
        for i in 0..32 {
            done(&mut split, &format!("a{i}"), Did::Task, "t", "2026-12-24", Effort::Quarter);
        }
        assert_eq!((xp(&whole), xp(&split)), (320, 320));
    }

    #[test]
    fn pressing_a_habit_ten_times_pays_once_a_day() {
        let mut data = Data::default();
        for i in 0..10 {
            done(&mut data, &format!("h{i}"), Did::Habit, "h", "2026-12-24", Effort::Quarter);
        }
        done(&mut data, "s", Did::Sub, "s", "2026-12-24", Effort::FullDay);
        assert_eq!(xp(&data), 10);
    }

    #[test]
    fn coming_back_after_three_full_days_is_welcomed_once_a_week() {
        let mut data = Data::default();
        done(&mut data, "a", Did::Task, "t", "2026-12-01", Effort::Quarter);
        done(&mut data, "b", Did::Task, "t", "2026-12-04", Effort::Quarter);
        assert_eq!(xp(&data), 20, "chỉ nghỉ trọn hai ngày");
        done(&mut data, "c", Did::Task, "t", "2026-12-08", Effort::Quarter);
        assert_eq!(xp(&data), 50, "nghỉ trọn ba ngày");
        done(&mut data, "d", Did::Task, "t", "2026-12-12", Effort::Quarter);
        assert_eq!(xp(&data), 60, "mới mừng bốn ngày trước");
    }
}
