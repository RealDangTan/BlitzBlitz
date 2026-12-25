//! Luật của Habit: đếm ngày đã làm đủ, Weekly goal, chuỗi, khi nào hiện trong Today.

use crate::t;
use crate::data::Data;
use crate::model::*;
use crate::rules::*;
use crate::time::*;
use std::collections::{BTreeMap, BTreeSet};

/// Khoảng thời gian để tính độ to của bong bóng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    Week,
    #[default]
    Month,
    Year,
}

impl Span {
    pub const ALL: [Span; 3] = [Span::Week, Span::Month, Span::Year];

    pub fn days(self) -> i64 {
        match self {
            Span::Week => 7,
            Span::Month => 30,
            Span::Year => 365,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Span::Week => t!("7 ngày"),
            Span::Month => t!("30 ngày"),
            Span::Year => t!("365 ngày"),
        }
    }
}

/// Mọi lần nhấn của một Habit.
pub fn presses<'a>(data: &'a Data, habit: &'a str) -> impl Iterator<Item = &'a Completion> {
    data.completions.values().filter(move |c| c.what == Did::Habit && c.of == habit)
}

/// Một ngày của một Habit: đã nhấn mấy lần, và cần mấy lần mới đủ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub times: u32,
    pub goal: u32,
}

impl Tally {
    /// Đủ Daily goal của ngày đó: ngày này tính là đã xong.
    pub fn is_full(self) -> bool {
        self.times > 0 && self.times >= self.goal
    }

    /// Mỗi lượt nhớ Daily goal lúc ghi. Một ngày có nhiều số thì lấy số nhỏ nhất, để ghi thêm không làm ngày đã đủ
    /// thành chưa đủ.
    pub(crate) fn add(&mut self, c: &Completion) {
        let goal = c.daily_goal.max(1).into();
        self.goal = if self.times == 0 { goal } else { self.goal.min(goal) };
        self.times += 1;
    }
}

/// Từng ngày có nhấn. Hôm nay tính theo Daily goal đang đặt, ngày cũ theo Daily goal của lúc đó.
pub fn by_day(data: &Data, habit: &Habit, today: Day) -> BTreeMap<Day, Tally> {
    let mut out: BTreeMap<Day, Tally> = BTreeMap::new();
    for c in presses(data, &habit.id) {
        out.entry(c.day).or_default().add(c);
    }
    if let Some(now) = out.get_mut(&today) {
        now.goal = habit.per_day();
    }
    out
}

/// Những ngày đã làm đủ Daily goal.
pub(crate) fn full_days(data: &Data, habit: &Habit, today: Day) -> BTreeSet<Day> {
    by_day(data, habit, today).into_iter().filter(|(_, t)| t.is_full()).map(|(day, _)| day).collect()
}

/// Mỗi Habit có bao nhiêu ngày làm đủ trong khoảng kết thúc ở `end`. Bong bóng to theo số này: nhấn tám lần một ngày
/// vẫn chỉ là một ngày.
pub fn counts(data: &Data, span: Span, end: Day, today: Day) -> BTreeMap<Id, u32> {
    let from = add_days(end, 1 - span.days());
    let mut days: BTreeMap<(&str, Day), Tally> = BTreeMap::new();
    for c in data.completions.values().filter(|c| c.what == Did::Habit && from <= c.day && c.day <= end) {
        days.entry((&c.of, c.day)).or_default().add(c);
    }
    let mut out = BTreeMap::new();
    for ((id, day), mut tally) in days {
        if let Some(h) = data.habits.get(id).filter(|_| day == today) {
            tally.goal = h.per_day();
        }
        if tally.is_full() {
            *out.entry(id.to_owned()).or_default() += 1;
        }
    }
    out
}

pub fn times_on(data: &Data, habit: &str, day: Day) -> u32 {
    presses(data, habit).filter(|c| c.day == day).count() as u32
}

/// Hôm nay đã làm đủ Daily goal đang đặt chưa.
pub fn is_full(data: &Data, habit: &Habit, today: Day) -> bool {
    times_on(data, &habit.id, today) >= habit.per_day()
}

/// Số ngày đã làm đủ, từ trước tới nay.
pub fn days_done(data: &Data, habit: &Habit, today: Day) -> u32 {
    full_days(data, habit, today).len() as u32
}

/// Số ngày đã làm đủ trong tháng này.
pub fn days_this_month(data: &Data, habit: &Habit, today: Day) -> u32 {
    use chrono::Datelike;
    full_days(data, habit, today).iter().filter(|d| (d.year(), d.month()) == (today.year(), today.month())).count() as u32
}

pub fn is_rest(data: &Data, habit: &str, day: Day) -> bool {
    data.rest_days.contains_key(&rest_id(habit, day))
}

pub fn rest_id(habit: &str, day: Day) -> Id {
    format!("r-{habit}-{day}")
}

pub fn log_id(habit: &str, day: Day) -> Id {
    format!("l-{habit}-{day}")
}

pub fn log_on<'a>(data: &'a Data, habit: &str, day: Day) -> Option<&'a HabitLog> {
    data.habit_logs.get(&log_id(habit, day))
}

/// Mọi ngày đã kể của một Habit, mới nhất trước.
pub fn logs<'a>(data: &'a Data, habit: &str) -> Vec<&'a HabitLog> {
    let mut all: Vec<_> = data.habit_logs.values().filter(|l| l.habit == habit).collect();
    all.sort_by_key(|l| std::cmp::Reverse(l.day));
    all
}

/// Vừa ghi một lần cho `day` thì có mời kể lại ngày đó không: Habit có bật, lần này vừa đủ Daily goal và ngày đó chưa
/// kể. Bỏ qua rồi thì những lần sau trong ngày không mời nữa.
pub fn invites_log(data: &Data, habit: &str, day: Day, today: Day) -> bool {
    let Some(h) = data.habits.get(habit).filter(|h| h.journal) else { return false };
    by_day(data, h, today).get(&day).is_some_and(|t| t.times == t.goal) && log_on(data, habit, day).is_none()
}

/// Weekly goal của tuần đang chạy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Week {
    /// Số ngày đã làm đủ Daily goal.
    pub days: u8,
    /// Weekly goal sau khi trừ Rest day.
    pub goal: u8,
}

impl Week {
    pub fn met(self) -> bool {
        self.days >= self.goal
    }

    /// "Tuần này 2 trên 4 ngày"
    pub fn text(self) -> String {
        t!("Tuần này {} trên {} ngày", self.days, self.goal)
    }

    fn of(data: &Data, habit: &Habit, full: &BTreeSet<Day>, start: Day, goal: u8) -> Week {
        let days = full.range(start..=add_days(start, 6)).count() as u8;
        let rests = (0..7).filter(|i| is_rest(data, &habit.id, add_days(start, *i))).count() as u8;
        Week { days, goal: goal.min(7 - rests) }
    }
}

/// Tuần này làm tới đâu rồi. `None` khi không đặt Weekly goal.
pub fn week(data: &Data, habit: &Habit, today: Day) -> Option<Week> {
    let start = week_start(today, data.prefs().sunday_first);
    habit.weekly_goal.map(|goal| Week::of(data, habit, &full_days(data, habit, today), start, goal))
}

/// Chuỗi đang có. Habit mỗi ngày thì đếm ngày, Habit có Weekly goal thì đếm tuần.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    pub long: u32,
    pub weeks: bool,
}

impl Streak {
    /// "Chuỗi 5 ngày", "Chuỗi 3 tuần". Chưa có chuỗi thì trống: không hiện số 0.
    pub fn text(self) -> String {
        match self {
            Streak { long: 0, .. } => String::new(),
            Streak { long, weeks: true } => t!("Chuỗi {long} tuần", long),
            Streak { long, .. } => t!("Chuỗi {long} ngày", long),
        }
    }
}

/// Đếm lùi từ hôm nay. Hôm nay chưa đủ thì chuỗi vẫn còn, vì ngày chưa hết. Tuần đang chạy chưa vào chuỗi: hết tuần mới
/// chốt. Rest day không nối thêm mà cũng không làm đứt.
pub fn streak(data: &Data, habit: &Habit, today: Day) -> Streak {
    let full = full_days(data, habit, today);
    let Some(first) = full.first().copied() else { return Streak { long: 0, weeks: habit.weekly_goal.is_some() } };
    let Some(goal) = habit.weekly_goal else {
        let mut long = u32::from(full.contains(&today));
        let mut day = add_days(today, -1);
        while day >= first {
            if full.contains(&day) {
                long += 1;
            } else if !is_rest(data, &habit.id, day) {
                break;
            }
            day = add_days(day, -1);
        }
        return Streak { long, weeks: false };
    };
    // Tuần cũ chấm theo Weekly goal của lúc đó.
    let sunday_first = data.prefs().sunday_first;
    let mut then: BTreeMap<Day, u8> = BTreeMap::new();
    for c in presses(data, &habit.id) {
        if let Some(goal) = c.weekly_goal {
            then.entry(week_start(c.day, sunday_first)).and_modify(|g| *g = goal.min(*g)).or_insert(goal);
        }
    }
    let mut long = 0;
    let mut start = add_days(week_start(today, sunday_first), -7);
    while add_days(start, 6) >= first {
        let week = Week::of(data, habit, &full, start, then.get(&start).copied().unwrap_or(goal));
        // Nghỉ cả tuần thì bỏ qua tuần đó.
        if week.goal > 0 {
            if !week.met() {
                break;
            }
            long += 1;
        }
        start = add_days(start, -7);
    }
    Streak { long, weeks: true }
}

/// Hôm đó có phải ngày đã chọn không. Chỉ xét khi đặt Weekly goal kèm những thứ cụ thể. Ngày khác vẫn ghi được và vẫn
/// tính vào tuần, chỉ là không hiện trong Today và không nhắc.
fn is_planned(habit: &Habit, day: Day) -> bool {
    use chrono::Datelike;
    habit.weekly_goal.is_none() || habit.weekdays.is_empty() || habit.weekdays.contains(&(day.weekday().num_days_from_monday() as u8))
}

/// Habit có hiện trong Today không: đúng ngày đã chọn, chưa đủ Daily goal, không nghỉ, chưa thành nếp, và tuần này chưa
/// đủ Weekly goal.
pub fn wants_today(data: &Data, habit: &Habit, clock: &Clock) -> bool {
    let today = clock.today();
    habit.is_live()
        && habit.settled.is_none()
        && is_planned(habit, today)
        && !is_full(data, habit, today)
        && !is_rest(data, &habit.id, today)
        && !week(data, habit, today).is_some_and(Week::met)
}

/// Lời nhắc lúc `at` còn đáng nhắc không: vẫn trong ngày đó, và chưa làm đủ số lần tính tới giờ đó.
pub fn wants_reminder(data: &Data, habit: &Habit, clock: &Clock, at: Millis) -> bool {
    let today = clock.today();
    clock.day_of(at) == today
        && wants_today(data, habit, clock)
        && times_on(data, &habit.id, today) < due_by(habit, &Clock { now: at, ..*clock })
}

/// Tới lúc này thì nên làm được mấy lần, khi chia đều Daily goal cho các giờ nhắc. Làm 5 lần với 5 giờ nhắc thì tới giờ
/// thứ ba là 3 lần; làm 8 lần với 2 giờ nhắc thì tới giờ đầu là 4 lần.
fn due_by(habit: &Habit, then: &Clock) -> u32 {
    let Some(Cue::Time(times)) = &habit.cue else { return habit.per_day() };
    // Ngày mới bắt đầu lúc 4 giờ sáng thì 1 giờ sáng đứng sau 22 giờ.
    let place = |m: Minute| (m + 1440 - then.day_start as Minute * 60) % 1440;
    let passed = times.iter().filter(|m| place(**m) <= place(then.minute())).count().max(1) as u32;
    (passed * habit.per_day()).div_ceil(times.len().max(1) as u32)
}

/// Đổi các giờ nhắc thì Daily goal chạy theo số giờ, trừ khi người dùng đã đặt nó khác đi.
pub fn follow_times(goal: u8, was: Option<&Cue>, now: Option<&Cue>) -> u8 {
    let count = |cue: Option<&Cue>| match cue {
        Some(Cue::Time(all)) => all.len().clamp(1, DAILY_GOAL_MOST.into()) as u8,
        _ => 1,
    };
    match now {
        Some(Cue::Time(_)) if goal == count(was) => count(now),
        _ => goal,
    }
}

/// Các giờ cách đều nhau, tính cả hai đầu. `until` sớm hơn `from` nghĩa là qua nửa đêm.
pub fn spread(from: Minute, until: Minute, every: Minute) -> Vec<Minute> {
    let long = (until + 1440 - from) % 1440;
    (0..=long).step_by(every.max(1).into()).take(DAILY_GOAL_MOST.into()).map(|m| (from + m) % 1440).collect()
}

/// Cue là một Habit khác và Habit đó vừa được làm hôm nay: bong bóng này sáng nhẹ lên. Cả hai làm nhiều lần thì mỗi
/// lần của Habit kia gợi một lần của Habit này.
pub fn is_cued(data: &Data, habit: &Habit, clock: &Clock) -> bool {
    let Some(Cue::After(first)) = &habit.cue else { return false };
    let today = clock.today();
    times_on(data, &habit.id, today) < times_on(data, first, today).min(habit.per_day())
}

/// Những Habit phải làm trước Habit này trong Stack của nó, gần nhất trước. Dữ liệu từ hai máy có thể nối thành vòng: gặp
/// lại một Habit thì dừng.
pub fn before<'a>(data: &'a Data, habit: &'a Habit) -> Vec<&'a Habit> {
    let mut all: Vec<&Habit> = vec![];
    let mut at = habit;
    while let Some(Cue::After(id)) = &at.cue {
        let Some(first) = data.habits.get(id).filter(|h| h.is_live()) else { break };
        if first.id == habit.id || all.iter().any(|h| h.id == first.id) {
            break;
        }
        all.push(first);
        at = first;
    }
    all
}

fn follows(habit: &Habit, first: &Habit) -> bool {
    matches!(&habit.cue, Some(Cue::After(id)) if *id == first.id)
}

/// Cả Stack có Habit này, theo thứ tự làm. Trống khi nó không nối với Habit nào.
pub fn stack<'a>(data: &'a Data, habit: &'a Habit) -> Vec<&'a Habit> {
    let live = data.live_habits();
    let mut all: Vec<&Habit> = vec![];
    let mut wait = vec![before(data, habit).last().copied().unwrap_or(habit)];
    while let Some(next) = wait.pop() {
        if all.iter().any(|h| h.id == next.id) {
            continue;
        }
        all.push(next);
        wait.extend(live.iter().rev().filter(|h| follows(h, next)));
    }
    if all.len() < 2 {
        all.clear();
    }
    all
}

/// Habit này làm thứ mấy trong Stack, tính từ 1. Hai Habit cùng làm sau một Habit thì cùng số. 0 khi nó đứng một mình.
pub fn step(data: &Data, habit: &Habit) -> u32 {
    let up = before(data, habit).len() as u32;
    if up > 0 || data.habits.values().any(|h| h.is_live() && follows(h, habit)) { up + 1 } else { 0 }
}

/// Đặt được Habit `id` ngay sau `first` không. Không được khi `first` đang đứng sau chính nó: hai bên đợi nhau thì không
/// biết bắt đầu từ đâu.
pub fn can_follow(data: &Data, id: &str, first: &Habit) -> bool {
    first.id != id && !before(data, first).iter().any(|h| h.id == id)
}

/// "Sau khi pha cà phê", "Lúc 7:00", "Lúc 14:00, 15:00 và 17:00". Habit làm Cue bị xóa thì còn lại tên của nó.
pub fn cue_text(data: &Data, habit: &Habit) -> String {
    match &habit.cue {
        None => String::new(),
        Some(Cue::Time(all)) => t!("Lúc {}", crate::fmt::times(all)),
        Some(Cue::Text(t)) => t!("Sau khi {t}", t),
        Some(Cue::After(id)) => match data.habits.get(id) {
            Some(h) => t!("Sau khi {}", h.name.to_lowercase()),
            None => String::new(),
        },
    }
}

/// Đủ số ngày đã làm để hỏi "Bạn có làm việc này mà không cần nghĩ không?".
pub fn ready_to_settle(data: &Data, habit: &Habit, today: Day) -> bool {
    let need = if habit.settle_asked == 0 { SETTLE_DAYS } else { habit.settle_asked + SETTLE_ASK_AGAIN };
    habit.is_live() && habit.settled.is_none() && days_done(data, habit, today) >= need
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn clock(day: &str) -> Clock {
        let c = Clock::new(0, 420);
        Clock { now: c.at(d(day), 720), ..c }
    }

    fn with(goal: Option<u8>, days: &[&str], rests: &[&str]) -> (Data, Habit) {
        let h = Habit { id: "h".into(), created: Some(1), weekly_goal: goal, ..Habit::default() };
        let mut data = Data::default();
        data.put(h.clone().into());
        for (i, day) in days.iter().enumerate() {
            let c = Completion { id: format!("c{i}"), created: Some(1), what: Did::Habit, of: "h".into(), day: d(day), ..Completion::default() };
            data.put(c.into());
        }
        for day in rests {
            let r = RestDay { id: rest_id("h", d(day)), created: Some(1), habit: "h".into(), day: d(day) };
            data.put(r.into());
        }
        (data, h)
    }

    #[test]
    fn rest_days_lower_the_goal() {
        let (data, h) = with(Some(5), &[], &["2026-12-21", "2026-12-22", "2026-12-23"]);
        assert_eq!(week(&data, &h, d("2026-12-25")), Some(Week { days: 0, goal: 4 }));
    }

    #[test]
    fn chosen_weekdays_hide_the_other_days_but_still_count_them() {
        let (data, h) = with(Some(2), &["2026-12-22"], &[]);
        // 24/12/2026 là thứ Năm, 25 là thứ Sáu.
        let h = Habit { weekdays: vec![0, 4], ..h };
        assert!(!wants_today(&data, &h, &clock("2026-12-24")));
        assert!(wants_today(&data, &h, &clock("2026-12-25")));
        assert_eq!(week(&data, &h, d("2026-12-25")), Some(Week { days: 1, goal: 2 }));
    }

    #[test]
    fn a_met_goal_leaves_today_until_the_next_week() {
        let (data, h) = with(Some(3), &["2026-12-21", "2026-12-23", "2026-12-25"], &[]);
        assert!(!wants_today(&data, &h, &clock("2026-12-26")));
        assert!(!wants_today(&data, &h, &clock("2026-12-27")));
        assert!(wants_today(&data, &h, &clock("2026-12-28")));
    }

    /// `n` lượt mỗi ngày, ghi lúc Habit đang có mục tiêu của `h`.
    fn log(data: &mut Data, h: &Habit, days: &[&str], n: usize) {
        for day in days {
            for i in 0..n {
                let id = format!("{day}-{i}-{}", data.completions.len());
                let c = Completion { id, created: Some(1), what: Did::Habit, of: h.id.clone(), day: d(day), daily_goal: h.daily_goal, weekly_goal: h.weekly_goal, ..Completion::default() };
                data.put(c.into());
            }
        }
    }

    fn water(goal: u8) -> (Data, Habit) {
        let (data, h) = with(None, &[], &[]);
        let h = Habit { daily_goal: goal, ..h };
        let mut data = data;
        data.put(h.clone().into());
        (data, h)
    }

    #[test]
    fn a_journaled_habit_invites_a_log_once_the_day_is_full() {
        let today = d("2026-12-25");
        let (mut data, h) = with(None, &["2026-12-24", "2026-12-25"], &[]);
        assert!(!invites_log(&data, "h", today, today));
        data.put(Habit { journal: true, daily_goal: 2, ..h.clone() }.into());
        assert!(!invites_log(&data, "h", today, today));
        // Ngày cũ theo Daily goal của lúc đó.
        assert!(invites_log(&data, "h", d("2026-12-24"), today));
        data.put(Habit { journal: true, ..h }.into());
        assert!(invites_log(&data, "h", today, today));
        assert!(!invites_log(&data, "h", d("2026-12-23"), today));
        data.put(HabitLog { id: log_id("h", today), created: Some(1), habit: "h".into(), day: today, feel: 4, text: String::new() }.into());
        assert!(!invites_log(&data, "h", today, today));
    }

    #[test]
    fn many_presses_in_a_day_are_one_day_for_the_bubble() {
        let today = d("2026-12-25");
        let (mut data, h) = water(8);
        let n = |data: &Data| counts(data, Span::Week, today, today).get("h").copied().unwrap_or(0);
        log(&mut data, &h, &["2026-12-24"], 8);
        log(&mut data, &h, &["2026-12-25"], 7);
        assert_eq!((n(&data), days_done(&data, &h, today)), (1, 1), "7 trên 8 thì hôm nay chưa tính");
        log(&mut data, &h, &["2026-12-25"], 1);
        assert_eq!(n(&data), 2);
        log(&mut data, &h, &["2026-12-25"], 5);
        assert_eq!((n(&data), days_done(&data, &h, today)), (2, 2), "nhấn thêm không làm bong bóng to hơn");
        assert_eq!(times_on(&data, "h", today), 13);
    }

    #[test]
    fn a_new_daily_goal_leaves_the_old_days_alone() {
        let today = d("2026-12-25");
        let (mut data, old) = water(1);
        log(&mut data, &old, &["2026-12-23", "2026-12-24", "2026-12-25"], 1);
        let h = Habit { daily_goal: 6, ..old };
        data.put(h.clone().into());
        assert_eq!(days_done(&data, &h, today), 2, "hôm nay theo mục tiêu mới");
        assert_eq!(streak(&data, &h, today).long, 2);
        // Ghi thêm vào ngày đã đủ thì nó vẫn đủ.
        log(&mut data, &h, &["2026-12-24"], 1);
        assert_eq!(by_day(&data, &h, today)[&d("2026-12-24")], Tally { times: 2, goal: 1 });
        // Lượt ghi từ trước khi có ô Daily goal cũng vậy.
        let (data, h) = with(None, &["2026-12-23", "2026-12-24"], &[]);
        assert_eq!(days_done(&data, &Habit { daily_goal: 6, ..h }, today), 2);
    }

    #[test]
    fn a_daily_streak_counts_full_days_in_a_row() {
        let today = d("2026-12-25");
        let (mut data, h) = water(3);
        assert_eq!(streak(&data, &h, today).text(), "");
        log(&mut data, &h, &["2026-12-20", "2026-12-22", "2026-12-23", "2026-12-24"], 3);
        log(&mut data, &h, &["2026-12-21", "2026-12-25"], 2);
        assert_eq!(streak(&data, &h, today).text(), "Chuỗi 3 ngày", "hôm nay chưa đủ thì chuỗi vẫn còn");
        log(&mut data, &h, &["2026-12-25"], 1);
        assert_eq!(streak(&data, &h, today).long, 4);
        // Ghi bù ngày thiếu thì chuỗi nối lại.
        log(&mut data, &h, &["2026-12-21"], 1);
        assert_eq!(streak(&data, &h, today).long, 6);
        assert_eq!(streak(&data, &h, d("2026-12-27")).long, 0);
    }

    #[test]
    fn a_rest_day_neither_adds_to_a_streak_nor_breaks_it() {
        let (data, h) = with(None, &["2026-12-21", "2026-12-22", "2026-12-24"], &["2026-12-23", "2026-12-25"]);
        assert_eq!(streak(&data, &h, d("2026-12-25")).long, 3);
    }

    #[test]
    fn a_weekly_streak_settles_when_the_week_ends() {
        // Hai tuần trọn 7 – 13 và 14 – 20, rồi tuần đang chạy 21 – 27.
        let gym = ["2026-12-07", "2026-12-08", "2026-12-10", "2026-12-12", "2026-12-14", "2026-12-15", "2026-12-17", "2026-12-20"];
        let (mut data, h) = with(Some(4), &gym, &[]);
        let at = |data: &Data, day| streak(data, &h, d(day)).text();
        log(&mut data, &h, &["2026-12-21", "2026-12-22", "2026-12-23", "2026-12-24"], 1);
        assert_eq!(week(&data, &h, d("2026-12-25")).unwrap().text(), "Tuần này 4 trên 4 ngày");
        assert_eq!(at(&data, "2026-12-27"), "Chuỗi 2 tuần", "đủ rồi nhưng tuần chưa hết");
        assert_eq!(at(&data, "2026-12-28"), "Chuỗi 3 tuần");
        // Tuần 28/12 – 3/1 không đủ thì chuỗi bắt đầu lại.
        assert_eq!(at(&data, "2027-01-03"), "Chuỗi 3 tuần");
        assert_eq!(at(&data, "2027-01-04"), "");
    }

    #[test]
    fn a_new_weekly_goal_leaves_the_old_weeks_alone() {
        let (mut data, old) = with(Some(2), &[], &[]);
        log(&mut data, &old, &["2026-12-15", "2026-12-17"], 1);
        let h = Habit { weekly_goal: Some(4), ..old };
        assert_eq!(streak(&data, &h, d("2026-12-25")).long, 1);
    }

    #[test]
    fn a_whole_week_of_rest_is_skipped() {
        let off = ["2026-12-14", "2026-12-15", "2026-12-16", "2026-12-17", "2026-12-18", "2026-12-19", "2026-12-20"];
        let (data, h) = with(Some(1), &["2026-12-09"], &off);
        assert_eq!(streak(&data, &h, d("2026-12-25")).long, 1);
    }

    #[test]
    fn a_reminder_stops_once_that_many_times_are_done() {
        let c = clock("2026-12-25");
        let day = c.today();
        let habit = |goal, times: &[Minute]| Habit { daily_goal: goal, cue: Cue::times(times.to_vec()), ..Habit { id: "h".into(), created: Some(1), ..Habit::default() } };
        let want = |h: &Habit, done: usize, minute| {
            let at = c.at(day, minute);
            let (data, _) = with(None, &vec!["2026-12-25"; done], &[]);
            wants_reminder(&data, h, &Clock { now: at, ..c }, at)
        };
        let water = habit(5, &[840, 900, 1020, 1200, 1320]);
        assert!(want(&water, 0, 840) && want(&water, 1, 900) && want(&water, 4, 1320));
        assert!(!want(&water, 2, 900) && !want(&water, 5, 1320));
        // Nhiều lần hơn số giờ nhắc: chia đều.
        let often = habit(8, &[600, 1200]);
        assert!(want(&often, 3, 600) && !want(&often, 4, 600) && want(&often, 7, 1200));
        // Một lần, nhắc nhiều giờ: nhắc tới khi làm xong.
        let pill = habit(1, &[480, 540, 600]);
        assert!(want(&pill, 0, 480) && want(&pill, 0, 600) && !want(&pill, 1, 540));
    }

    #[test]
    fn a_reminder_after_midnight_belongs_to_the_day_before() {
        let c = clock("2026-12-25");
        let h = Habit { id: "h".into(), created: Some(1), daily_goal: 2, cue: Cue::times([60, 1320]), ..Habit::default() };
        let at = c.at(d("2026-12-26"), 60);
        let (data, _) = with(None, &["2026-12-25"], &[]);
        assert!(wants_reminder(&data, &h, &Clock { now: at, ..c }, at));
        assert!(!wants_reminder(&data, &h, &clock("2026-12-26"), at), "ngày đã qua thì thôi");
    }

    #[test]
    fn the_daily_goal_follows_the_times_until_it_is_set_by_hand() {
        let cue = |n: Minute| Cue::times((0..n).map(|i| 480 + i * 60));
        assert_eq!(follow_times(1, None, cue(5).as_ref()), 5);
        assert_eq!(follow_times(5, cue(5).as_ref(), cue(4).as_ref()), 4);
        assert_eq!(follow_times(8, cue(5).as_ref(), cue(4).as_ref()), 8);
        assert_eq!(follow_times(5, cue(5).as_ref(), None), 5);
    }

    #[test]
    fn evenly_spread_times_include_both_ends() {
        assert_eq!(spread(480, 1320, 60).len(), 15);
        assert_eq!(spread(840, 1080, 120), [840, 960, 1080]);
        assert_eq!(spread(1320, 60, 60), [1320, 1380, 0, 60]);
        assert_eq!(spread(480, 480, 60), [480]);
    }

    #[test]
    fn one_time_is_saved_the_old_way() {
        let json = |c: &Cue| serde_json::to_string(c).unwrap();
        let (one, many) = (Cue::times([420]).unwrap(), Cue::times([900, 840, 900]).unwrap());
        assert_eq!((json(&one).as_str(), json(&many).as_str()), (r#"{"time":420}"#, r#"{"time":[840,900]}"#));
        for c in [one, many] {
            assert_eq!(serde_json::from_str::<Cue>(&json(&c)).unwrap(), c);
        }
        assert_eq!(cue_text(&Data::default(), &Habit { cue: Cue::times([840, 900, 1020]), ..Habit::default() }), "Lúc 14:00, 15:00 và 17:00");
    }

    #[test]
    fn a_habit_without_a_goal_shows_every_day() {
        let (data, h) = with(None, &["2026-12-24"], &[]);
        assert!(wants_today(&data, &h, &clock("2026-12-25")));
        assert!(!wants_today(&data, &h, &clock("2026-12-24")));
    }

    fn linked(all: &[(&str, Option<&str>)]) -> Data {
        let mut data = Data::default();
        for (i, (id, after)) in all.iter().enumerate() {
            let cue = after.map(|a| Cue::After(a.into()));
            data.put(Habit { id: (*id).into(), order: i as f64, cue, ..Habit::default() }.into());
        }
        data
    }

    #[test]
    fn habits_that_follow_each_other_form_a_stack() {
        let data = linked(&[("a", None), ("b", Some("a")), ("c", Some("b")), ("d", Some("a")), ("alone", None)]);
        let ids = |id: &str| stack(&data, &data.habits[id]).into_iter().map(|h| h.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids("c"), ["a", "b", "c", "d"]);
        assert_eq!(ids("a"), ids("d"));
        assert!(ids("alone").is_empty());
        assert_eq!(["a", "b", "c", "d", "alone"].map(|id| step(&data, &data.habits[id])), [1, 2, 3, 2, 0]);
    }

    #[test]
    fn a_stack_never_closes_into_a_loop() {
        let data = linked(&[("a", None), ("b", Some("a")), ("c", Some("b"))]);
        let can = |id: &str, first: &str| can_follow(&data, id, &data.habits[first]);
        assert_eq!([can("a", "a"), can("a", "c"), can("b", "c"), can("c", "a")], [false, false, false, true]);
        // Hai máy cùng sửa lúc mất mạng thì vẫn có thể thành vòng: phải dừng được.
        let round = linked(&[("a", Some("b")), ("b", Some("a"))]);
        assert_eq!(stack(&round, &round.habits["a"]).len(), 2);
    }

    #[test]
    fn a_stowed_habit_leaves_its_stack() {
        let mut data = linked(&[("a", None), ("b", Some("a"))]);
        let a = data.habits["a"].clone();
        data.put(Habit { stowed: true, ..a }.into());
        assert_eq!((step(&data, &data.habits["b"]), stack(&data, &data.habits["b"]).len()), (0, 0));
    }
}
