//! Nhìn một cái là biết: việc nào sắp tới giờ, ngày nào bận, nhịp Habit của tuần, và nhật ký.

use crate::data::Data;
use crate::fmt;
use crate::habits;
use crate::model::*;
use crate::t;
use crate::time::*;
use crate::today::by_priority;
use chrono::Datelike;

// ---- Vạch của ngày

/// "Im lặng ban đêm" đang tắt thì vạch của ngày coi 23 giờ là giờ đi ngủ, bằng giờ gợi ý khi bật cài đặt đó.
const BEDTIME: u8 = 23;

/// Một việc hay ghi chú có giờ trong ngày đang chạy.
#[derive(Clone, Debug, PartialEq)]
pub struct Timed {
    pub id: Id,
    pub title: String,
    /// Màu của Task folder.
    pub hue: Hue,
    pub at: Millis,
    /// Lúc xong, theo giờ kết thúc hoặc Effort người dùng tự chọn. Không biết thì bằng `at`.
    pub until: Millis,
    pub done: bool,
}

/// Mọi việc có giờ từ lúc bắt đầu ngày tới lúc bắt đầu ngày mai, sớm trước. Việc đã bấm Dời thì đứng ở giờ mới.
pub fn timed(data: &Data, clock: &Clock) -> Vec<Timed> {
    let today = clock.today();
    let one = |t: &Task| {
        let from = t.time?;
        let start = clock.at(t.plan?.start, from);
        let at = t.snoozed.map_or(start, |to| to.max(start));
        if clock.day_of(at) != today || t.form == Form::Count || !(data.is_shown(t) || t.is_done()) {
            return None;
        }
        let long = match t.until {
            Some(end) => end.saturating_sub(from),
            None if t.effort_chosen => t.effort.minutes(),
            None => 0,
        };
        let hue = data.folder_look(data.folder_of(t)).1;
        Some(Timed { id: t.id.clone(), title: t.title.clone(), hue, at, until: at + long as i64 * MINUTE_MS, done: t.is_done() })
    };
    let mut all: Vec<Timed> = data.tasks.values().filter_map(one).collect();
    all.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    all
}

/// Chỗ của một thời điểm trên vạch của ngày, phần trăm. Vạch dài đúng 24 giờ, từ lúc bắt đầu ngày.
pub fn on_day_bar(clock: &Clock, at: Millis) -> f64 {
    let gone = (at - clock.start_of(clock.today())) as f64 / DAY_MS as f64;
    gone.clamp(0.0, 1.0) * 100.0
}

/// Giờ đi ngủ trên vạch của ngày, phần trăm. App không hỏi giờ ngủ, nên lấy lúc bắt đầu "Im lặng ban đêm".
pub fn bed_on_bar(data: &Data, clock: &Clock) -> f64 {
    let hour = data.prefs().hush.map_or(BEDTIME, |(from, _)| from);
    match (hour as i64 - clock.day_start as i64).rem_euclid(24) {
        // Trùng giờ bắt đầu ngày thì cả vạch là buổi tối, vô nghĩa: coi như không có.
        0 => 100.0,
        after => after as f64 / 24.0 * 100.0,
    }
}

// ---- Sắp tới giờ

/// Còn chừng này phút thì là sắp tới: vừa đủ để gác việc đang làm và chuẩn bị.
const NEAR: i64 = 15;
/// Tới giờ rồi thì còn báo thêm chừng này phút, sau đó nhường chỗ cho việc kế. Không bao giờ nói là trễ.
const LINGER: i64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Far,
    Near,
    Now,
}

/// Việc có giờ kế tiếp trong hôm nay.
#[derive(Clone, Debug, PartialEq)]
pub struct Soon {
    pub task: Timed,
    pub wait: Wait,
    /// Còn bao nhiêu phút, 0 khi đã tới giờ.
    pub minutes: i64,
}

pub fn soon(data: &Data, clock: &Clock) -> Option<Soon> {
    let task = timed(data, clock).into_iter().find(|t| !t.done && t.at + LINGER * MINUTE_MS > clock.now)?;
    let minutes = (task.at - clock.now + MINUTE_MS - 1).div_euclid(MINUTE_MS).max(0);
    let wait = match minutes {
        0 => Wait::Now,
        1..=NEAR => Wait::Near,
        _ => Wait::Far,
    };
    Some(Soon { task, wait, minutes })
}

impl Soon {
    /// "3 giờ nữa", "15 phút nữa", "Tới giờ rồi". Còn lâu thì làm tròn, để con số không nhảy từng phút.
    pub fn text(&self) -> String {
        match (self.wait, self.minutes) {
            (Wait::Now, _) => t!("Tới giờ rồi").into(),
            (Wait::Near, n) => t!("{n} phút nữa", n),
            (Wait::Far, n) if n < 60 => {
                let n = n / 5 * 5;
                t!("{n} phút nữa", n)
            }
            (Wait::Far, n) => {
                let n = (n + 30) / 60;
                t!("{n} giờ nữa", n)
            }
        }
    }
}

// ---- Đếm ngày

/// Một tờ lịch xé: còn bao nhiêu ngày tới một dịp, hoặc đã bao nhiêu ngày.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub id: Id,
    pub title: String,
    pub hue: Hue,
    /// 0 là đúng hôm nay.
    pub days: i64,
    /// Đang đếm lên từ một ngày đã qua.
    pub up: bool,
}

/// Các đếm ngày gần nhất, nhiều nhất `most`. Dịp sắp tới đứng trước, còn chỗ thì mới tới những thứ đang đếm lên.
pub fn sheets(data: &Data, today: Day, most: usize) -> Vec<Sheet> {
    let one = |t: &Task| {
        let r = t.reading(today)?;
        Some(Sheet { id: t.id.clone(), title: t.title.clone(), hue: t.paper(), days: r.days, up: r.up && r.days > 0 })
    };
    let mut all: Vec<Sheet> = data.tasks.values().filter(|t| data.is_shown(t)).filter_map(one).collect();
    all.sort_by(|a, b| (a.up, a.days, &a.id).cmp(&(b.up, b.days, &b.id)));
    all.truncate(most);
    all
}

// ---- Nhịp tuần này

/// Một Habit có Weekly goal, và tuần này đã làm được mấy buổi.
#[derive(Clone, Debug, PartialEq)]
pub struct Pace {
    pub id: Id,
    pub name: String,
    pub icon: String,
    pub hue: Hue,
    pub days: u8,
    pub goal: u8,
    /// Hôm nay đã làm đủ, không ghi thêm được nữa.
    pub full: bool,
}

impl Pace {
    pub fn left(&self) -> u8 {
        self.goal.saturating_sub(self.days)
    }

    /// Chỉ nói còn mấy buổi nữa là đủ, không bao giờ nói là chậm hay thiếu.
    pub fn text(&self) -> String {
        match self.left() {
            0 => t!("đủ tuần này!").into(),
            n => t!("còn {n} buổi là đủ", n),
        }
    }
}

/// Theo thứ tự người dùng xếp. Đủ rồi vẫn đứng nguyên chỗ, để hàng không nhảy dưới con trỏ. Tuần nghỉ trọn thì không kể.
pub fn paces(data: &Data, today: Day) -> Vec<Pace> {
    let one = |h: &Habit| {
        let week = habits::week(data, h, today).filter(|w| w.goal > 0)?;
        let full = habits::is_full(data, h, today);
        Some(Pace { id: h.id.clone(), name: h.name.clone(), icon: h.icon.clone(), hue: h.hue, days: week.days, goal: week.goal, full })
    };
    data.live_habits().into_iter().filter(|h| h.settled.is_none()).filter_map(one).collect()
}

// ---- Lịch tháng

/// Một ô của lịch tháng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthDay {
    pub day: Day,
    /// Ngày mấy trong tháng, để viết vào ô.
    pub number: u32,
    /// Thuộc tháng đang xem. Không thì là ngày của tháng trước hay tháng sau, điền cho đủ tuần.
    pub inside: bool,
    pub tasks: usize,
}

impl MonthDay {
    /// Bận chừng nào, 0 tới 3, để vẽ thành vạch. Từ 4 việc trở lên thì trông như nhau.
    pub fn busy(&self) -> u8 {
        match self.tasks {
            0 => 0,
            1 => 1,
            2..=3 => 2,
            _ => 3,
        }
    }
}

type Sits = (Option<Plan>, Option<Day>);

/// Việc này nằm ở những ngày nào trên lịch. Việc còn phải làm thì ở ngày định làm và hạn chót, từ hôm nay trở đi; việc đã
/// xong thì ở ngày làm xong. Nhờ vậy ngày đã qua chỉ kể những gì làm được, không nhắc việc còn dở.
fn sits(data: &Data, clock: &Clock, t: &Task) -> Sits {
    let today = clock.today();
    if let Some(at) = t.done_at.filter(|_| t.is_done()) {
        return (Some(Plan::on(clock.day_of(at))).filter(|p| p.end < today), None);
    }
    if !data.is_active(t) {
        return (None, None);
    }
    let plan = t.plan.filter(|p| p.end >= today).map(|p| Plan { start: p.start.max(today), end: p.end });
    (plan, t.deadline.filter(|d| *d >= today))
}

fn is_on((plan, due): Sits, day: Day) -> bool {
    plan.is_some_and(|p| p.covers(day)) || due == Some(day)
}

/// Chỗ của việc mẹ. Sub-task nằm cùng ngày với việc mẹ thì chỉ đếm việc mẹ.
fn parent_sits(data: &Data, clock: &Clock, t: &Task) -> Sits {
    t.parent.as_ref().and_then(|p| data.tasks.get(p)).map_or((None, None), |p| sits(data, clock, p))
}

/// "Tháng 12", tên của tháng có ngày `of`.
pub fn month_title(of: Day, today: Day) -> String {
    fmt::month(of.year(), of.month(), today)
}

/// Các ô của tháng có ngày `of`, đủ từng tuần, bắt đầu từ thứ người dùng chọn.
pub fn month(data: &Data, clock: &Clock, of: Day) -> Vec<MonthDay> {
    let (year, month) = (of.year(), of.month());
    let from = week_start(clamp_day(year, month, 1), data.prefs().sunday_first);
    let weeks = days_between(from, clamp_day(year, month, 31)) / 7 + 1;
    let cell = |i| {
        let day = add_days(from, i);
        MonthDay { day, number: day.day(), inside: day.month() == month, tasks: 0 }
    };
    count_tasks(data, clock, (0..weeks * 7).map(cell).collect())
}

/// Bảy ngày của tuần này, bắt đầu từ thứ người dùng chọn.
pub fn week(data: &Data, clock: &Clock) -> Vec<MonthDay> {
    let from = week_start(clock.today(), data.prefs().sunday_first);
    let cell = |i| {
        let day = add_days(from, i);
        MonthDay { day, number: day.day(), inside: true, tasks: 0 }
    };
    count_tasks(data, clock, (0..7).map(cell).collect())
}

fn count_tasks(data: &Data, clock: &Clock, mut cells: Vec<MonthDay>) -> Vec<MonthDay> {
    for t in data.tasks.values() {
        let own = sits(data, clock, t);
        if own == (None, None) {
            continue;
        }
        let parent = parent_sits(data, clock, t);
        for c in cells.iter_mut().filter(|c| is_on(own, c.day) && !is_on(parent, c.day)) {
            c.tasks += 1;
        }
    }
    cells
}

/// Việc của một ngày, việc còn phải làm đứng trước. Việc vừa xong hôm nay vẫn còn đó, để tick nhầm thì bỏ được.
pub fn on_day(data: &Data, clock: &Clock, day: Day) -> Vec<Task> {
    let just = |t: &Task| t.is_done() && t.done_at.is_some_and(|at| clock.day_of(at) == clock.today()) && is_on((t.plan, t.deadline), day);
    let here = |t: &&Task| just(t) || (is_on(sits(data, clock, t), day) && !is_on(parent_sits(data, clock, t), day));
    let mut all: Vec<Task> = data.tasks.values().filter(here).cloned().collect();
    all.sort_by(|a, b| a.is_done().cmp(&b.is_done()).then_with(|| by_priority(a, b)));
    all
}

/// "3 việc, gần nhất 18:00", tên việc khi ngày đó chỉ có một, hoặc "chưa có gì". Đứng sau "Ngày 23: ".
pub fn day_text(data: &Data, clock: &Clock, day: Day) -> String {
    let today = clock.today();
    let here = |t: &&Task| is_on(sits(data, clock, t), day) && !is_on(parent_sits(data, clock, t), day);
    let list: Vec<&Task> = data.tasks.values().filter(here).collect();
    let n = list.len();
    if day < today {
        return match list.as_slice() {
            [] => t!("thảnh thơi").into(),
            [one] => t!("xong “{}”", one.title),
            _ => t!("xong {n} việc", n),
        };
    }
    // Việc nhiều ngày thì giờ chỉ là giờ của ngày đầu. Hôm nay thì chỉ kể giờ còn ở phía trước.
    let ahead = |t: &&Task| t.time.filter(|m| t.plan.is_some_and(|p| p.start == day) && clock.at(day, *m) > clock.now);
    let first = list.iter().filter_map(ahead).min().map(fmt::time);
    match (list.as_slice(), first) {
        ([], _) => t!("chưa có gì").into(),
        ([one], None) => one.title.clone(),
        ([one], Some(time)) => format!("{}, {time}", one.title),
        (_, None) => t!("{n} việc", n),
        (_, Some(time)) => t!("{n} việc, gần nhất {time}", n, time),
    }
}

// ---- Nhật ký

/// `most` dòng nhật ký mới nhất của một ngày, dòng cũ đứng trên.
pub fn log_on(data: &Data, day: Day, most: usize) -> Vec<&LogLine> {
    let mut all: Vec<&LogLine> = data.log_lines.values().filter(|l| l.day == day).collect();
    all.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
    all.split_off(all.len().saturating_sub(most))
}

/// Project của dòng nhật ký gần nhất, để dòng sau khỏi phải chọn lại. `None` khi dòng đó không gắn, hoặc Project đã đóng.
pub fn log_project(data: &Data) -> Option<&Project> {
    let last = data.log_lines.values().max_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)))?;
    data.projects.get(last.project.as_ref()?).filter(|p| p.trashed.is_none() && p.closed.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::count::{Again, Count};

    fn d(day: u32) -> Day {
        Day::from_ymd_opt(2026, 12, day).unwrap()
    }

    /// Thứ Tư 23/12/2026, đúng ngày trong bản vẽ.
    fn at(h: Minute, m: Minute) -> Clock {
        Clock::new(Clock::new(0, 420).at(d(23), h * 60 + m), 420)
    }

    fn task(id: &str, plan: Option<Day>, time: Option<Minute>) -> Task {
        Task { id: id.into(), title: id.into(), created: Some(1), plan: plan.map(Plan::on), time, ..Task::default() }
    }

    fn data(tasks: Vec<Task>) -> Data {
        let mut data = Data::default();
        for t in tasks {
            data.put(t.into());
        }
        data
    }

    fn names(list: &[Timed]) -> Vec<&str> {
        list.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn the_day_runs_from_its_own_start_to_the_next_one() {
        let c = at(15, 7);
        let count = Task { form: Form::Count, count: Some(Count::on(d(23))), ..task("đếm", None, Some(540)) };
        let all = data(vec![
            task("tối", Some(d(23)), Some(21 * 60)),
            task("sáng", Some(d(23)), Some(9 * 60)),
            // 1 giờ sáng ngày 24 vẫn là cuối ngày 23, còn 1 giờ sáng ngày 23 thì thuộc hôm trước.
            task("khuya", Some(d(24)), Some(60)),
            task("đêm qua", Some(d(23)), Some(60)),
            task("không giờ", Some(d(23)), None),
            count,
        ]);
        assert_eq!(names(&timed(&all, &c)), ["sáng", "tối", "khuya"]);
        assert!((on_day_bar(&c, c.now) - 46.3).abs() < 0.1);
        assert_eq!((on_day_bar(&c, c.now - DAY_MS), on_day_bar(&c, c.now + DAY_MS)), (0.0, 100.0));
    }

    #[test]
    fn length_comes_from_the_end_time_or_a_chosen_effort() {
        let c = at(8, 0);
        let long = |t: Task| {
            let all = timed(&data(vec![t]), &c);
            (all[0].until - all[0].at) / MINUTE_MS
        };
        let plain = task("a", Some(d(23)), Some(540));
        assert_eq!(long(plain.clone()), 0);
        assert_eq!(long(Task { effort: Effort::Hour, effort_chosen: true, ..plain.clone() }), 60);
        assert_eq!(long(Task { until: Some(630), effort_chosen: true, ..plain }), 90);
    }

    #[test]
    fn bedtime_is_when_the_quiet_hours_begin() {
        let c = at(12, 0);
        let hush = |hush| {
            let mut data = Data::default();
            data.put(Prefs { hush, ..Prefs::default() }.into());
            bed_on_bar(&data, &c)
        };
        assert!((bed_on_bar(&Data::default(), &c) - 79.17).abs() < 0.01);
        assert_eq!((hush(Some((22, 7))), hush(None)), (75.0, bed_on_bar(&Data::default(), &c)));
        assert_eq!((hush(Some((1, 8))), hush(Some((4, 8)))), (87.5, 100.0));
    }

    #[test]
    fn soon_counts_down_then_gives_way_without_ever_saying_late() {
        let all = data(vec![task("gọi quán", Some(d(23)), Some(18 * 60)), task("gym", Some(d(23)), Some(20 * 60))]);
        let say = |h, m| soon(&all, &at(h, m)).map(|s| (s.task.id.clone(), s.wait, s.text()));
        let one = |id: &str, wait, text: &str| Some((id.to_owned(), wait, text.to_owned()));
        assert_eq!(say(15, 7), one("gọi quán", Wait::Far, "3 giờ nữa"));
        assert_eq!(say(17, 13), one("gọi quán", Wait::Far, "45 phút nữa"));
        assert_eq!(say(17, 45), one("gọi quán", Wait::Near, "15 phút nữa"));
        assert_eq!(say(18, 0), one("gọi quán", Wait::Now, "Tới giờ rồi"));
        assert_eq!(say(18, 9), one("gọi quán", Wait::Now, "Tới giờ rồi"));
        assert_eq!(say(18, 10), one("gym", Wait::Far, "2 giờ nữa"));
        assert_eq!(say(21, 0), None);
    }

    #[test]
    fn soon_follows_a_snooze_and_skips_what_is_done() {
        let c = at(9, 5);
        let moved = Task { snoozed: Some(at(10, 0).now), ..task("dời", Some(d(23)), Some(540)) };
        let done = Task { done_at: Some(at(8, 0).now), ..task("xong", Some(d(23)), Some(545)) };
        let next = soon(&data(vec![moved, done.clone()]), &c).unwrap();
        assert_eq!((next.task.id.as_str(), next.minutes), ("dời", 55));
        assert_eq!(soon(&data(vec![done]), &c), None);
    }

    #[test]
    fn the_nearest_days_come_first_and_counting_up_fills_the_rest() {
        let count = |id: &str, count: Count| Task { form: Form::Count, count: Some(count), ..task(id, None, None) };
        let all = data(vec![
            count("tết", Count::on(Day::from_ymd_opt(2027, 2, 6).unwrap())),
            count("bỏ thuốc", Count { up: true, ..Count::on(d(1)) }),
            count("sinh nhật bố", Count { again: Again::Year, ..Count::on(Day::from_ymd_opt(1960, 1, 2).unwrap()) }),
            count("hôm nay", Count::on(d(23))),
            task("việc thường", Some(d(24)), None),
        ]);
        let list = |most| sheets(&all, d(23), most).into_iter().map(|s| (s.id, s.days, s.up)).collect::<Vec<_>>();
        assert_eq!(list(3), [("hôm nay".to_owned(), 0, false), ("sinh nhật bố".to_owned(), 10, false), ("tết".to_owned(), 45, false)]);
        assert_eq!(list(9).last(), Some(&("bỏ thuốc".to_owned(), 22, true)));
    }

    #[test]
    fn the_week_only_says_how_many_are_left() {
        let mut all = Data::default();
        let gym = Habit { id: "gym".into(), name: "Tập gym".into(), weekly_goal: Some(2), ..Habit::default() };
        all.put(gym.clone().into());
        all.put(Habit { id: "nước".into(), ..Habit::default() }.into());
        all.put(Habit { id: "nếp".into(), settled: Some(d(1)), ..gym }.into());
        let pace = |all: &Data| paces(all, d(23)).into_iter().map(|p| (p.id.clone(), p.days, p.full, p.text())).collect::<Vec<_>>();
        assert_eq!(pace(&all), [("gym".to_owned(), 0, false, "còn 2 buổi là đủ".to_owned())]);
        for day in [21, 23] {
            let done = Completion { id: format!("c{day}"), what: Did::Habit, of: "gym".into(), day: d(day), ..Completion::default() };
            all.put(done.into());
        }
        assert_eq!(pace(&all), [("gym".to_owned(), 2, true, "đủ tuần này!".to_owned())]);
    }

    #[test]
    fn a_month_fills_whole_weeks() {
        let c = at(15, 0);
        let mut all = Data::default();
        let cells = month(&all, &c, d(23));
        assert_eq!((cells.len(), cells[0].number, cells[0].inside, cells[1].inside), (35, 30, false, true));
        all.put(Prefs { sunday_first: true, ..Prefs::default() }.into());
        assert_eq!(month(&all, &c, d(1))[0].number, 29);
        assert_eq!((month_title(d(1), d(23)), month_title(d(1), add_days(d(23), 30))), ("Tháng 12".into(), "Tháng 12/2026".into()));
        // Tháng 2/2027 bắt đầu vào thứ Hai và có đúng 28 ngày.
        assert_eq!(month(&Data::default(), &c, Day::from_ymd_opt(2027, 2, 9).unwrap()).len(), 28);
    }

    #[test]
    fn a_day_counts_plans_deadlines_and_only_wins_of_the_past() {
        let c = at(15, 0);
        let sub = Task { parent: Some("tuần".into()), ..task("bước", Some(d(24)), None) };
        let all = data(vec![
            Task { plan: Some(Plan::span(d(21), d(24))), ..task("tuần", None, None) },
            sub,
            Task { deadline: Some(d(24)), ..task("nộp", None, None) },
            task("cũ", Some(d(20)), None),
            Task { done_at: Some(at(9, 0).now - 2 * DAY_MS), ..task("đã xong", Some(d(21)), None) },
        ]);
        let cells = month(&all, &c, d(1));
        let on = |day| cells.iter().find(|c| c.day == d(day)).unwrap().tasks;
        assert_eq!((on(20), on(21), on(22), on(23), on(24), on(25)), (0, 1, 0, 1, 2, 0));
        assert_eq!(cells.iter().map(MonthDay::busy).max(), Some(2));
        assert_eq!(day_text(&all, &c, d(20)), "thảnh thơi");
        assert_eq!(day_text(&all, &c, d(21)), "xong “đã xong”");
        assert_eq!(day_text(&all, &c, d(24)), "2 việc");
        assert_eq!(day_text(&all, &c, d(30)), "chưa có gì");
    }

    #[test]
    fn the_week_keeps_what_was_ticked_today() {
        let c = at(15, 0);
        let all = data(vec![
            task("còn", Some(d(23)), None),
            Task { done_at: Some(at(9, 0).now), ..task("vừa xong", Some(d(23)), None) },
            Task { done_at: Some(at(9, 0).now - 2 * DAY_MS), ..task("xong từ trước", Some(d(23)), None) },
        ]);
        let titles: Vec<String> = on_day(&all, &c, d(23)).into_iter().map(|t| t.title).collect();
        assert_eq!(titles, ["còn", "vừa xong"]);
        let week = week(&all, &c);
        assert_eq!((week.len(), week.iter().find(|x| x.day == d(23)).unwrap().tasks), (7, 1));
    }

    #[test]
    fn a_day_names_its_next_hour() {
        let c = at(15, 0);
        let all = data(vec![
            task("sáng", Some(d(23)), Some(540)),
            task("gọi quán", Some(d(23)), Some(1080)),
            task("gym", Some(d(23)), Some(1200)),
            task("cà phê", Some(d(26)), Some(540)),
        ]);
        assert_eq!(day_text(&all, &c, d(23)), "3 việc, gần nhất 18:00");
        assert_eq!(day_text(&all, &c, d(26)), "cà phê, 9:00");
    }

    #[test]
    fn the_log_keeps_the_last_lines_and_the_last_project() {
        let mut all = Data::default();
        all.put(Project { id: "app".into(), ..Project::default() }.into());
        for (i, project) in [None, Some("app"), None, None, Some("app")].into_iter().enumerate() {
            let line = LogLine { id: format!("l{i}"), at: i as Millis, day: d(23), project: project.map(Into::into), ..LogLine::default() };
            all.put(line.into());
        }
        let last = |all: &Data| log_on(all, d(23), 4).iter().map(|l| l.id.clone()).collect::<Vec<_>>();
        assert_eq!(last(&all), ["l1", "l2", "l3", "l4"]);
        assert_eq!(log_project(&all).map(|p| p.id.as_str()), Some("app"));
        all.put(Project { id: "app".into(), closed: Some(d(23)), ..Project::default() }.into());
        assert_eq!(log_project(&all), None);
        assert!(log_on(&all, d(22), 4).is_empty());
    }
}
