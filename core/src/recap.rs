//! D23, D25 tới D28. Nhìn lại: hôm nay đã xong gì, việc cũ có từ lúc nào, khép ngày, cả năm, và đời theo tuần.
//!
//! Chỉ kể việc đã làm. Ngày hay tuần không có gì thì không nói gì về nó.

use crate::data::Data;
use crate::habits::Tally;
use crate::model::*;
use crate::rules::{PICKS_A_DAY, effort_xp};
use crate::time::*;
use crate::{fmt, lang, t, today};
use chrono::Datelike;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Từ lúc này mới mời khép ngày: đủ muộn để việc trong ngày đã gần xong, đủ sớm để không phải thức đợi.
pub const CLOSE_FROM: Minute = 18 * 60;
/// Nhiều hơn số việc trọng tâm một dòng, để luôn còn một việc để đổi.
pub const TOMORROW_ROWS: usize = PICKS_A_DAY + 1;
/// Từ bấy nhiêu việc thì ô đậm lên một nấc. Cùng mốc với lịch Năm trong app, để hai nơi tô giống nhau.
pub const HEAT_FROM: [u32; 6] = [0, 1, 2, 4, 6, 8];
/// Số năm và số tuần mỗi năm trong "Đời theo tuần".
pub const YEARS: usize = 6;
pub const WEEKS: usize = 52;

/// Việc đã xong, mỗi việc một lần: từng Task, và mỗi ngày làm đủ của một Habit, lấy lần nhấn cuối. Sub-task nằm trong
/// Task của nó nên không kể riêng.
fn finished(data: &Data, today: Day) -> Vec<&Completion> {
    let mut out = Vec::new();
    let mut days: BTreeMap<(&str, Day), (Tally, &Completion)> = BTreeMap::new();
    for c in data.completions.values() {
        match c.what {
            Did::Task => out.push(c),
            Did::Habit => {
                let (tally, last) = days.entry((&c.of, c.day)).or_insert((Tally::default(), c));
                tally.add(c);
                if c.at > last.at {
                    *last = c;
                }
            }
            Did::Sub => {}
        }
    }
    for ((habit, day), (mut tally, last)) in days {
        // Hôm nay theo Daily goal đang đặt, như trong Today.
        if let Some(h) = data.habits.get(habit).filter(|_| day == today) {
            tally.goal = h.per_day();
        }
        if tally.is_full() {
            out.push(last);
        }
    }
    out
}

/// Việc đã xong hôm nay, mới nhất trước.
pub fn done_today(data: &Data, clock: &Clock) -> Vec<Completion> {
    let today = clock.today();
    let mut out: Vec<Completion> = finished(data, today).into_iter().filter(|c| c.day == today).cloned().collect();
    out.sort_by(|a, b| (b.at, &b.id).cmp(&(a.at, &a.id)));
    out
}

/// "Bạn ghi lại hồi tháng 10". Chỉ nói tháng, vì đếm số ngày đã qua thì nghe như trách.
pub fn noted(clock: &Clock, created: Option<Millis>) -> String {
    let Some(at) = created else { return String::new() };
    let (then, today) = (clock.day_of(at), clock.today());
    if (then.year(), then.month()) == (today.year(), today.month()) {
        return t!("Bạn ghi lại trong tháng này").into();
    }
    t!("Bạn ghi lại hồi {}", lang::mid(&fmt::month(then.year(), then.month(), today)))
}

/// Đã tới giờ mời khép ngày chưa. Sau nửa đêm mà ngày mới chưa bắt đầu thì vẫn là tối hôm đó.
pub fn is_evening(clock: &Clock) -> bool {
    let now = clock.minute();
    now >= CLOSE_FROM || now < Minute::from(clock.day_start) * 60
}

/// Vài việc cho "Mai định làm gì?", kèm đã là việc trọng tâm của ngày mai chưa. Thứ tự không theo việc nào đang được
/// chọn, để bấm sao thì dòng không nhảy đi chỗ khác.
pub fn tomorrow(data: &Data, clock: &Clock) -> Vec<(Task, bool)> {
    let clock = Clock { now: clock.now + DAY_MS, ..*clock };
    let picks = today::picks_on(data, clock.today());
    let mut out: Vec<(Task, bool)> =
        picks.iter().filter_map(|p| data.tasks.get(&p.task)).filter(|t| data.is_active(t)).map(|t| (t.clone(), true)).collect();
    let room = TOMORROW_ROWS.saturating_sub(out.len());
    out.extend(today::pick_ideas(data, &clock).into_iter().take(room).map(|t| (t, false)));
    out.sort_by_key(|(t, _)| (t.deadline.unwrap_or(Day::MAX), Reverse(t.priority), t.created, t.id.clone()));
    out
}

/// Một năm trên bản đồ nhiệt: mỗi cột một tuần, mỗi ô một ngày.
#[derive(Clone, Debug, PartialEq)]
pub struct YearMap {
    pub year: i32,
    /// Số việc đã xong của từng ngày, từ 1/1.
    pub days: Vec<u32>,
    /// Số ô trống trước ngày 1/1 trong cột đầu.
    lead: usize,
}

impl YearMap {
    pub fn total(&self) -> u32 {
        self.days.iter().sum()
    }

    pub fn day(&self, i: usize) -> Day {
        add_days(clamp_day(self.year, 1, 1), i as i64)
    }

    /// Ngày 1 của mỗi tháng là ngày thứ mấy, kèm tháng đó.
    pub fn months(&self) -> impl Iterator<Item = (usize, u32)> {
        let first = self.day(0);
        let year = self.year;
        (1..=12).map(move |m| (days_between(first, clamp_day(year, m, 1)) as usize, m))
    }

    /// Cột và hàng của ngày thứ `i`.
    pub fn cell(&self, i: usize) -> (usize, usize) {
        ((self.lead + i) / 7, (self.lead + i) % 7)
    }

    /// Ngày nằm ở ô này. Hai đầu năm có vài ô không thuộc năm nào cả.
    pub fn at(&self, col: usize, row: usize) -> Option<usize> {
        (col * 7 + row).checked_sub(self.lead).filter(|i| row < 7 && *i < self.days.len())
    }
}

/// Ô có bấy nhiêu việc thì tô nấc màu nào.
pub fn heat(count: u32) -> usize {
    HEAT_FROM.iter().rposition(|from| count >= *from).unwrap_or_default()
}

pub fn year(data: &Data, today: Day) -> YearMap {
    let year = today.year();
    let first = clamp_day(year, 1, 1);
    let mut days = vec![0; days_between(first, clamp_day(year, 12, 31)) as usize + 1];
    for c in finished(data, today) {
        if let Some(n) = usize::try_from(days_between(first, c.day)).ok().and_then(|i| days.get_mut(i)) {
            *n += 1;
        }
    }
    let lead = days_between(week_start(first, data.prefs().sunday_first), first) as usize;
    YearMap { year, days, lead }
}

/// Các tuần mà một Project được làm nhiều nhất.
#[derive(Clone, Debug, PartialEq)]
pub struct WeekGroup {
    pub name: String,
    pub hue: Hue,
    /// Hàng (năm) và cột (tuần).
    pub cells: Vec<(usize, usize)>,
}

/// "Đời theo tuần": mỗi hàng một năm, mỗi ô một tuần.
#[derive(Clone, Debug, PartialEq)]
pub struct WeekMap {
    /// Năm ở hàng đầu.
    pub first: i32,
    /// Tuần này.
    pub here: (usize, usize),
    /// Project có mặt nhiều tuần nhất đứng trước, việc không thuộc Project nào đứng cuối.
    pub groups: Vec<WeekGroup>,
}

/// Tuần thứ mấy của năm. Đếm từ 1/1, nên mỗi năm có đúng 52 ô; mấy ngày thừa cuối năm nằm chung ô cuối.
fn week_of(day: Day) -> usize {
    (day.ordinal0() as usize / 7).min(WEEKS - 1)
}

/// Mỗi tuần thuộc về Project được bỏ nhiều công sức nhất tuần đó, tính theo Effort. Tuần có làm mà không có Project nào
/// thì vẫn được tô, vì đó cũng là việc đã làm.
///
/// Sáu năm bắt đầu từ năm đầu tiên có việc, rồi trôi dần để luôn có năm nay: người mới dùng thấy những năm phía trước
/// chứ không phải năm hàng trống phía sau.
pub fn weeks(data: &Data, today: Day) -> WeekMap {
    let done = finished(data, today);
    let this = today.year();
    let earliest = done.iter().map(|c| c.day.year()).min().unwrap_or(this);
    let first = earliest.clamp(this - (YEARS as i32 - 1), this);
    let cell = |day: Day| Some((usize::try_from(day.year() - first).ok().filter(|row| *row < YEARS)?, week_of(day)));

    let mut weeks: BTreeMap<(usize, usize), BTreeMap<&str, i64>> = BTreeMap::new();
    let mut names: BTreeMap<&str, &str> = BTreeMap::new();
    for c in done {
        let Some(at) = cell(c.day) else { continue };
        let week = weeks.entry(at).or_default();
        if let Some(p) = &c.project {
            *week.entry(&p.id).or_default() += effort_xp(c.effort);
            names.insert(&p.id, &p.name);
        }
    }
    // Bằng nhau thì lấy `id` nhỏ hơn, để máy nào cũng tô như nhau.
    let most = |week: &BTreeMap<&str, i64>| week.iter().max_by_key(|(id, xp)| (**xp, Reverse(**id))).map(|(id, _)| (*id).to_owned());
    let mut groups: BTreeMap<Option<Id>, Vec<(usize, usize)>> = BTreeMap::new();
    for (at, week) in &weeks {
        groups.entry(most(week)).or_default().push(*at);
    }
    let mut out: Vec<(bool, WeekGroup)> = groups
        .into_iter()
        .map(|(id, cells)| {
            let project = id.as_ref().and_then(|id| data.projects.get(id));
            let old = id.as_ref().and_then(|id| names.get(id.as_str()));
            let name = project.map(|p| p.name.as_str()).or(old.copied()).unwrap_or(t!("Việc khác")).to_owned();
            (id.is_none(), WeekGroup { name, hue: project.map_or(Hue::Gray, |p| p.hue), cells })
        })
        .collect();
    out.sort_by_key(|(other, g)| (*other, Reverse(g.cells.len())));
    WeekMap { first, here: ((this - first) as usize, week_of(today)), groups: out.into_iter().map(|(_, g)| g).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn at(day: &str, minute: Minute) -> Clock {
        Clock::new(Clock::new(0, 420).at(d(day), minute), 420)
    }

    fn done(data: &mut Data, id: &str, what: Did, of: &str, clock: Clock) -> Completion {
        let c = Completion { id: id.into(), created: Some(clock.now), what, of: of.into(), at: clock.now, tz: 420, day: clock.today(), ..Completion::default() };
        data.put(c.clone().into());
        c
    }

    /// Một việc của Project này, xong vào ngày này.
    fn work(data: &mut Data, id: &str, day: &str, project: Option<&str>, effort: Effort) {
        let c = done(data, id, Did::Task, id, at(day, 600));
        let project = project.map(|p| Then { id: p.into(), name: format!("Tên {p}") });
        data.put(Completion { project, effort, ..c }.into());
    }

    #[test]
    fn today_lists_tasks_and_full_habits_newest_first() {
        let mut data = Data::default();
        data.put(Habit { id: "nuoc".into(), daily_goal: 3, ..Habit::default() }.into());
        data.put(Habit { id: "sach".into(), daily_goal: 2, ..Habit::default() }.into());
        done(&mut data, "a", Did::Task, "a", at("2026-12-25", 480));
        done(&mut data, "cu", Did::Task, "cu", at("2026-12-24", 480));
        done(&mut data, "con", Did::Sub, "con", at("2026-12-25", 500));
        done(&mut data, "n1", Did::Habit, "nuoc", at("2026-12-25", 510));
        done(&mut data, "s1", Did::Habit, "sach", at("2026-12-25", 520));
        done(&mut data, "s2", Did::Habit, "sach", at("2026-12-25", 530));
        // Một giờ sáng hôm sau vẫn là hôm nay.
        done(&mut data, "khuya", Did::Task, "khuya", at("2026-12-26", 60));
        let ids: Vec<Id> = done_today(&data, &at("2026-12-26", 90)).into_iter().map(|c| c.id).collect();
        assert_eq!(ids, ["khuya", "s2", "a"], "nước mới 1 trên 3 lần nên chưa kể");
    }

    #[test]
    fn an_old_task_says_the_month_it_was_written_down() {
        let now = at("2026-12-25", 600);
        let from = |day: &str| noted(&now, Some(at(day, 600).now));
        assert_eq!(from("2026-10-03"), "Bạn ghi lại hồi tháng 10");
        assert_eq!(from("2025-12-03"), "Bạn ghi lại hồi tháng 12/2025");
        assert_eq!(from("2026-12-03"), "Bạn ghi lại trong tháng này");
        assert_eq!(noted(&now, None), "");
    }

    #[test]
    fn the_evening_lasts_until_the_new_day_starts() {
        let is = |minute| is_evening(&at("2026-12-25", minute));
        assert_eq!((is(17 * 60 + 59), is(18 * 60), is(60), is(4 * 60)), (false, true, true, false));
    }

    #[test]
    fn starring_a_task_for_tomorrow_does_not_move_its_row() {
        let mut data = Data::default();
        let today = d("2026-12-25");
        for (n, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
            data.put(Task { id: id.into(), title: id.into(), created: Some(n as i64), plan: Some(Plan::on(today)), ..Task::default() }.into());
        }
        let rows = |data: &Data| -> Vec<(Id, bool)> { tomorrow(data, &at("2026-12-25", 1200)).into_iter().map(|(t, on)| (t.id, on)).collect() };
        let before = rows(&data);
        assert_eq!((before.len(), before.iter().any(|r| r.1)), (TOMORROW_ROWS, false));
        let star = before[2].0.clone();
        data.put(Pick { id: "p".into(), created: Some(9), task: star.clone(), day: d("2026-12-26"), order: 0.0 }.into());
        let after = rows(&data);
        assert_eq!(after.iter().map(|r| &r.0).collect::<Vec<_>>(), before.iter().map(|r| &r.0).collect::<Vec<_>>());
        assert_eq!(after.iter().filter(|r| r.1).map(|r| &r.0).collect::<Vec<_>>(), [&star]);
    }

    #[test]
    fn a_year_counts_every_day_and_finds_it_back_from_its_cell() {
        let mut data = Data::default();
        done(&mut data, "a", Did::Task, "a", at("2026-01-01", 600));
        done(&mut data, "b", Did::Task, "b", at("2026-12-25", 600));
        done(&mut data, "c", Did::Task, "c", at("2026-12-25", 700));
        done(&mut data, "cu", Did::Task, "cu", at("2025-12-31", 600));
        let y = year(&data, d("2026-12-25"));
        assert_eq!((y.year, y.days.len(), y.total()), (2026, 365, 3));
        // 1/1/2026 là thứ Năm: ba ô đầu cột không thuộc năm nay.
        assert_eq!((y.cell(0), y.at(0, 3), y.at(0, 2), y.at(0, 7)), ((0, 3), Some(0), None, None));
        let (col, row) = y.cell(358);
        assert_eq!((y.at(col, row), y.day(358), y.days[358]), (Some(358), d("2026-12-25"), 2));
        assert_eq!(y.at(52, 6), None, "sau 31/12");
        assert_eq!(y.months().take(3).collect::<Vec<_>>(), [(0, 1), (31, 2), (59, 3)]);
    }

    #[test]
    fn a_day_gets_darker_with_more_work() {
        assert_eq!([0, 1, 2, 3, 4, 6, 8, 40].map(heat), [0, 1, 2, 2, 3, 4, 5, 5]);
    }

    #[test]
    fn a_week_belongs_to_the_project_with_the_most_effort() {
        let mut data = Data::default();
        data.put(Project { id: "gom".into(), name: "Xưởng gốm".into(), hue: Hue::Coral, ..Project::default() }.into());
        // Tuần đầu năm: ba việc nhỏ của "web" vẫn ít công hơn một việc nửa ngày của "gom".
        for (n, day) in ["2026-01-01", "2026-01-02", "2026-01-03"].into_iter().enumerate() {
            work(&mut data, &format!("w{n}"), day, Some("web"), Effort::Quarter);
        }
        work(&mut data, "g", "2026-01-07", Some("gom"), Effort::HalfDay);
        work(&mut data, "g2", "2026-01-15", Some("gom"), Effort::Hour);
        // Tuần sau: "web" đã bị xóa, tên lấy từ lúc làm. Rồi một tuần không có Project nào.
        work(&mut data, "w9", "2026-01-08", Some("web"), Effort::Quarter);
        work(&mut data, "x", "2026-12-31", None, Effort::FullDay);
        let w = weeks(&data, d("2026-12-31"));
        assert_eq!((w.first, w.here), (2026, (0, 51)));
        let got: Vec<_> = w.groups.iter().map(|g| (g.name.as_str(), g.hue, g.cells.clone())).collect();
        assert_eq!(
            got,
            [
                ("Xưởng gốm", Hue::Coral, vec![(0, 0), (0, 2)]),
                ("Tên web", Hue::Gray, vec![(0, 1)]),
                ("Việc khác", Hue::Gray, vec![(0, 51)]),
            ]
        );
    }

    #[test]
    fn the_six_years_start_with_the_first_work_and_always_hold_this_year() {
        let mut data = Data::default();
        assert_eq!((weeks(&data, d("2026-12-25")).first, weeks(&data, d("2026-12-25")).here.0), (2026, 0));
        work(&mut data, "a", "2026-12-25", None, Effort::Hour);
        assert_eq!((weeks(&data, d("2029-03-01")).first, weeks(&data, d("2029-03-01")).here), (2026, (3, 8)));
        assert_eq!((weeks(&data, d("2040-03-01")).first, weeks(&data, d("2040-03-01")).here.0), (2035, 5));
        assert!(weeks(&data, d("2040-03-01")).groups.is_empty(), "năm 2026 đã trôi khỏi bảng");
    }
}
