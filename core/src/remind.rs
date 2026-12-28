//! Lời nhắc: khi nào thẻ nhắc phải hiện.

use crate::t;
use crate::data::Data;
use crate::fmt;
use crate::habits;
use crate::model::*;
use crate::nudge::Nudges;
use crate::rules::COUNT_AT;
use crate::time::*;
use crate::wire::Go;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Task,
    Habit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    pub at: Millis,
    pub what: What,
    pub id: Id,
}

impl Reminder {
    /// Hai lần tính ra cùng một khóa là cùng một lời nhắc, để không nhắc hai lần.
    pub fn key(&self) -> String {
        format!("{}@{}", self.id, self.at)
    }

    /// Thẻ nhắc đã hiện rồi thì còn đáng giữ không: chưa ai trả lời ở máy nào, việc chưa xong và chưa dời sang giờ khác,
    /// habit chưa đủ số lần tính tới giờ nhắc.
    pub fn still_due(&self, data: &Data, clock: &Clock) -> bool {
        let open = |heard: Option<Millis>| heard.is_none_or(|at| at < self.at);
        match self.what {
            What::Task => data.tasks.get(&self.id).is_some_and(|t| data.is_shown(t) && open(t.heard) && !self.is_moved(data, clock, t)),
            What::Habit => data.habits.get(&self.id).is_some_and(|h| open(h.heard) && habits::wants_reminder(data, h, clock, self.at)),
        }
    }

    /// Việc này sẽ nhắc lại vào một giờ muộn hơn, nên thẻ của giờ cũ không còn nghĩa. Đếm ngày thì năm nào cũng nhắc lại.
    fn is_moved(&self, data: &Data, clock: &Clock, t: &Task) -> bool {
        t.form != Form::Count && of_task(data, clock, t).is_some_and(|at| at > self.at)
    }
}

/// Lời nhắc của Habit được tính xa nhất chừng này ngày.
const HABIT_DAYS: i64 = 15;

/// Lúc cần nhắc một Task. Đếm ngày thì là lần nhắc kế tiếp kể từ bây giờ.
pub fn of_task(data: &Data, clock: &Clock, t: &Task) -> Option<Millis> {
    after(data, clock, t, clock.now)
}

/// Như [`of_task`], nhưng đếm ngày thì tính lần nhắc kế tiếp kể từ `since`.
fn after(data: &Data, clock: &Clock, t: &Task, since: Millis) -> Option<Millis> {
    if !data.is_shown(t) {
        return None;
    }
    if t.form == Form::Count {
        // Đếm ngày còn nhắc lại nhiều năm sau, nên một lần Dời đã qua không được chặn các lần sau.
        let snoozed = t.snoozed.filter(|at| *at > since);
        return snoozed.into_iter().chain(of_count(clock, t, since)).min();
    }
    // Người dùng tự chọn giờ khi bấm Dời thì nhắc đúng giờ đó.
    if t.snoozed.is_some() {
        return t.snoozed;
    }
    Some(clock.at(t.plan?.start, t.time?) - lead(&data.prefs(), t)? as i64 * MINUTE_MS)
}

/// Nhắc trước giờ bắt đầu bao nhiêu phút. `None` là không nhắc.
fn lead(prefs: &Prefs, t: &Task) -> Option<u16> {
    match t.remind {
        Some(Remind::Off) => None,
        Some(Remind::Before(n)) => Some(n),
        None => prefs.lead,
    }
}

/// Lần nhắc kế tiếp của một đếm ngày, theo số ngày báo trước của nó.
fn of_count(clock: &Clock, t: &Task, since: Millis) -> Option<Millis> {
    let c = t.counting()?;
    let ahead = c.ahead? as i64;
    let mut from = add_days(Clock { now: since, ..*clock }.wall_day(), ahead);
    loop {
        let day = c.next(from)?;
        let at = clock.at(add_days(day, -ahead), t.time.unwrap_or(COUNT_AT));
        if at > since {
            return Some(at);
        }
        from = add_days(day, 1);
    }
}

/// Dòng chữ dưới tên việc trong thông báo. Ghi chú thì không rủ làm, đếm ngày thì nói con số của ngày nhắc.
pub fn words(clock: &Clock, t: &Task, at: Millis) -> String {
    match t.form {
        Form::Todo => t!("Tới giờ rồi. Bạn làm luôn nhé?").into(),
        Form::Note => t!("Bạn đã hẹn xem lại ghi chú này.").into(),
        Form::Count => t.reading(Clock { now: at, ..*clock }.wall_day()).map(|r| r.text()).unwrap_or_default(),
    }
}

/// Có đặt lời nhắc không, cho icon chuông. Không xét lời nhắc đó đã qua hay chưa.
pub fn has_alarm(data: &Data, t: &Task) -> bool {
    let set = match t.counting() {
        Some(c) => c.ahead.is_some(),
        None => t.snoozed.is_some() || t.plan.is_some() && t.time.is_some() && lead(&data.prefs(), t).is_some(),
    };
    data.is_shown(t) && set
}

impl Data {
    /// Số Sub-task còn mở có đặt lời nhắc, cho con số cạnh icon chuông trên thẻ.
    pub fn sub_alarms(&self, task: &Task) -> usize {
        self.subs(&task.id).filter(|s| has_alarm(self, s)).count()
    }
}

/// Mọi lời nhắc trong khoảng `(from, to]`, sớm trước. App ngủ dậy muộn thì đưa `from` là lần tính trước.
pub fn between(data: &Data, clock: &Clock, from: Millis, to: Millis) -> Vec<Reminder> {
    let within = |at: &Millis| from < *at && *at <= to;
    let mut out: Vec<Reminder> = data
        .tasks
        .values()
        .filter_map(|t| after(data, clock, t, from).filter(within).map(|at| Reminder { at, what: What::Task, id: t.id.clone() }))
        .collect();
    // Giờ chọn khi bấm Báo lại thì nhắc đúng một lần, kể cả khi Habit đó vốn không nhắc theo giờ.
    for h in data.habits.values() {
        if let Some(at) = h.snoozed.filter(within)
            && habits::wants_reminder(data, h, &Clock { now: at, ..*clock }, at)
        {
            out.push(Reminder { at, what: What::Habit, id: h.id.clone() });
        }
    }
    // Giờ nhắc Habit luôn tròn phút. Nhịp nền hỏi hai lần mỗi giây, nên chưa sang phút mới thì khỏi đọc các lần nhấn.
    let habits = if from.div_euclid(MINUTE_MS) < to.div_euclid(MINUTE_MS) { data.live_habits() } else { vec![] };
    // Thêm một ngày ở mỗi đầu, vì 1 giờ sáng thuộc ngày hôm trước.
    let first = add_days(clock.day_of(from.max(to - HABIT_DAYS * DAY_MS)), -1);
    let days: Vec<Day> = (0..=days_between(first, clock.day_of(to)) + 1).map(|n| add_days(first, n)).collect();
    for h in habits {
        let Some(Cue::Time(times)) = &h.cue else { continue };
        let mut nudges = Nudges::of(data, h, clock);
        let times = nudges.as_ref().map_or(times.clone(), |n| vec![n.minute]);
        for (day, minute) in days.iter().flat_map(|day| times.iter().map(move |m| (*day, *m))) {
            let at = clock.at(day, minute);
            let on = clock.day_of(at);
            let allowed = || nudges.as_ref().is_none_or(|n| n.allows(on, at));
            if within(&at) && h.snoozed != Some(at) && allowed() && habits::wants_reminder(data, h, &Clock { now: at, ..*clock }, at) {
                // Thẻ đã qua thì dữ liệu biết có hiện hay không, máy ngủ thì không hiện. Chỉ thẻ sắp tới mới phải đoán.
                if at > clock.now
                    && let Some(n) = &mut nudges
                {
                    n.show(on, at);
                }
                out.push(Reminder { at, what: What::Habit, id: h.id.clone() });
            }
        }
    }
    out.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    out
}

/// Lời nhắc vừa tới trong khoảng `(from, to]` và bây giờ còn đáng nhắc. Máy ngủ qua nhiều giờ nhắc của cùng một việc thì
/// chỉ nhắc giờ cuối, không dồn lại.
pub fn fresh(data: &Data, clock: &Clock, from: Millis, to: Millis) -> Vec<Reminder> {
    let all = between(data, clock, from, to);
    let last = |i: usize, r: &Reminder| !all[i + 1..].iter().any(|next| (next.what, &next.id) == (r.what, &r.id));
    all.iter().enumerate().filter(|(i, r)| last(*i, r) && r.still_due(data, clock)).map(|(_, r)| r.clone()).collect()
}

/// Lời nhắc này chỉ hiện chứ không kêu: nó tới trong giờ im lặng. Lời nhắc tới lúc máy đang ngủ thì xét theo giờ nó
/// thật sự hiện ra. Giờ người dùng tự chọn khi bấm Dời hay Báo lại thì vẫn kêu.
pub fn is_silent(data: &Data, clock: &Clock, r: &Reminder) -> bool {
    let then = Clock { now: clock.now.max(r.at), ..*clock };
    let chosen = match r.what {
        What::Task => data.tasks.get(&r.id).is_some_and(|t| t.snoozed == Some(r.at)),
        What::Habit => data.habits.get(&r.id).is_some_and(|h| h.snoozed == Some(r.at)),
    };
    !chosen && is_quiet(data.prefs().hush, then.minute())
}

/// Phút này có nằm trong giờ im lặng không.
pub fn is_quiet(hush: Option<(u8, u8)>, minute: Minute) -> bool {
    let Some((from, to)) = hush.filter(|(a, b)| a != b) else { return false };
    let (from, to) = (from as Minute * 60, to as Minute * 60);
    if from < to { from <= minute && minute < to } else { minute >= from || minute < to }
}

/// Thẻ nhắc đang hiện.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub what: What,
    pub id: Id,
    /// Lúc lời nhắc tới. Cùng một việc được nhắc lại thì đây là một thẻ mới.
    pub at: Millis,
    pub title: String,
    /// "15:00, đến giờ rồi · Inbox"
    pub line: String,
    /// Chỉ Habit có.
    pub icon: Option<(String, Hue)>,
    /// Tick xong được. Ghi chú và đếm ngày thì chỉ xem.
    pub tick: bool,
    /// Còn bao nhiêu lời nhắc khác đợi sau thẻ này.
    pub more: usize,
}

impl Card {
    /// Bấm vào thẻ thì mở app ở đúng việc này.
    pub fn go(&self) -> Go {
        match self.what {
            What::Task => Go::Task(self.id.clone()),
            What::Habit => Go::Habit(self.id.clone()),
        }
    }
}

/// Những gì thẻ nhắc của một Habit kể quanh bong bóng của nó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HabitFace {
    pub title: String,
    pub icon: String,
    pub hue: Hue,
    /// Số ngày đã làm đủ, từ trước tới nay.
    pub days: u32,
    /// Hôm nay đã làm mấy lần, trên mấy lần.
    pub today: u32,
    pub goal: u32,
    /// "Chuỗi 5 ngày", "Tuần này 2 trên 4 ngày", "Ít nhất: đọc một trang". Chưa có gì để nói thì trống.
    pub streak: String,
    pub week: String,
    pub least: String,
}

impl HabitFace {
    pub fn is_full(&self) -> bool {
        self.goal > 0 && self.today >= self.goal
    }

    /// Câu mừng khi vừa ghi xong. Mỗi lần một câu khác.
    pub fn cheer(&self) -> &'static str {
        [t!("Quá đã!"), t!("Xong rồi!"), t!("Đỉnh thật!"), t!("Tuyệt vời!")][(self.days + self.today) as usize % 4]
    }

    /// Dòng dưới câu mừng. Habit nhiều lần một ngày mà chưa đủ thì nói đã được mấy lần.
    pub fn news(&self) -> String {
        let n = self.days;
        if !self.is_full() {
            t!("Hôm nay được {}/{} lần", self.today, self.goal)
        } else if self.streak.is_empty() {
            t!("{n} ngày rồi", n)
        } else {
            self.streak.clone()
        }
    }
}

pub fn habit_face(data: &Data, clock: &Clock, id: &str) -> Option<HabitFace> {
    let (h, today) = (data.habits.get(id)?, clock.today());
    let least = h.least.trim();
    Some(HabitFace {
        title: h.name.clone(),
        icon: h.icon.clone(),
        hue: h.hue,
        days: habits::days_done(data, h, today),
        today: habits::times_on(data, id, today),
        goal: h.per_day(),
        streak: habits::streak(data, h, today).text(),
        week: habits::week(data, h, today).map(habits::Week::text).unwrap_or_default(),
        least: if least.is_empty() { String::new() } else { t!("Ít nhất: {}", least) },
    })
}

/// Nhiều lời nhắc cùng lúc thì mỗi lần hiện một, cái tới trước lên trước.
pub fn card(data: &Data, clock: &Clock, due: &[Reminder]) -> Option<Card> {
    let mut wait = due.iter().filter(|r| r.still_due(data, clock));
    let r = wait.next()?;
    let mut tick = true;
    let (title, line, icon) = match r.what {
        What::Task => {
            let t = data.tasks.get(&r.id)?;
            tick = t.form == Form::Todo;
            let when = if t.form == Form::Count { words(clock, t, r.at) } else { due_text(clock, t, r.at) };
            (t.title.clone(), format!("{when} · {}", data.place_name(t)), None)
        }
        What::Habit => {
            let h = data.habits.get(&r.id)?;
            let time = Clock { now: r.at, ..*clock }.minute();
            (h.name.clone(), t!("{}, đến giờ rồi", fmt::time(time)), Some((h.icon.clone(), h.hue)))
        }
    };
    Some(Card { what: r.what, id: r.id.clone(), at: r.at, title, line, icon, tick, more: wait.count() })
}

/// "15:00, đến giờ rồi", hoặc "15:00, còn 10 phút" khi người dùng muốn được nhắc sớm. `at` là lúc lời nhắc tới.
fn due_text(clock: &Clock, t: &Task, at: Millis) -> String {
    let planned = t.plan.zip(t.time).map(|(p, m)| clock.at(p.start, m)).filter(|p| *p > at);
    let time = fmt::time(Clock { now: planned.unwrap_or(at), ..*clock }.minute());
    match planned {
        Some(p) => t!("{time}, còn {} phút", (p - at + MINUTE_MS - 1) / MINUTE_MS, time),
        None => t!("{time}, đến giờ rồi", time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: Minute, m: Minute) -> Clock {
        let base = Clock::new(0, 420);
        let day = Day::from_ymd_opt(2026, 12, 23).unwrap();
        Clock::new(base.at(day, h * 60 + m), 420)
    }

    fn task(h: Minute, m: Minute) -> Task {
        let day = at(12, 0).today();
        Task { id: "t".into(), created: Some(1), plan: Some(Plan::on(day)), time: Some(h * 60 + m), ..Task::default() }
    }

    fn with(t: Task) -> Data {
        let mut data = Data::default();
        data.put(t.into());
        data
    }

    /// Người dùng đã bật "Im lặng ban đêm" với giờ gợi ý.
    fn hushed(mut data: Data) -> Data {
        data.put(Prefs { hush: Some((23, 7)), created: Some(1), ..data.prefs() }.into());
        data
    }

    #[test]
    fn a_task_with_a_time_reminds_at_that_time() {
        let data = with(task(15, 0));
        let c = at(12, 0);
        let found = between(&data, &c, c.now, c.now + DAY_MS);
        assert_eq!(found, [Reminder { at: at(15, 0).now, what: What::Task, id: "t".into() }]);
        assert!(between(&data, &c, at(15, 0).now, c.now + DAY_MS).is_empty());
    }

    #[test]
    fn lead_time_and_off_are_respected() {
        let c = at(12, 0);
        let early = Task { remind: Some(Remind::Before(10)), ..task(15, 0) };
        assert_eq!(of_task(&with(early.clone()), &c, &early), Some(at(14, 50).now));
        let off = Task { remind: Some(Remind::Off), ..task(15, 0) };
        assert_eq!(of_task(&with(off.clone()), &c, &off), None);
    }

    #[test]
    fn out_of_the_box_a_late_task_rings_at_its_own_time() {
        let c = at(12, 0);
        let data = with(task(23, 30));
        let found = between(&data, &c, c.now, c.now + DAY_MS);
        assert_eq!(found, [Reminder { at: at(23, 30).now, what: What::Task, id: "t".into() }]);
        assert!(!is_silent(&data, &at(23, 30), &found[0]));
    }

    #[test]
    fn night_reminders_come_on_time_but_silent() {
        let c = at(12, 0);
        let late = task(23, 30);
        let data = hushed(with(late.clone()));
        assert_eq!(of_task(&data, &c, &late), Some(at(23, 30).now));
        let r = |at| Reminder { at, what: What::Task, id: "t".into() };
        assert!(is_silent(&data, &c, &r(at(23, 30).now)));
        assert!(!is_silent(&data, &c, &r(at(15, 0).now)));
        // Lời nhắc 22 giờ tới lúc máy đang ngủ, hiện ra lúc nửa đêm.
        assert!(is_silent(&data, &at(23, 50), &r(at(22, 0).now)));
    }

    #[test]
    fn a_chosen_snooze_still_rings_at_night() {
        let c = at(22, 45);
        let t = Task { snoozed: Some(at(23, 45).now), ..task(22, 45) };
        let data = hushed(with(t.clone()));
        assert_eq!(of_task(&data, &c, &t), Some(at(23, 45).now));
        assert!(!is_silent(&data, &c, &Reminder { at: at(23, 45).now, what: What::Task, id: "t".into() }));
        let habit = |at| Reminder { at, what: What::Habit, id: "h".into() };
        let mut data = hushed(water(0));
        assert!(is_silent(&data, &c, &habit(at(23, 5).now)));
        let h = Habit { snoozed: Some(at(23, 5).now), ..data.habits["h"].clone() };
        data.put(h.into());
        assert!(!is_silent(&data, &c, &habit(at(23, 5).now)));
    }

    #[test]
    fn done_and_someday_tasks_stay_quiet() {
        let c = at(12, 0);
        for t in [
            Task { done_at: Some(1), ..task(15, 0) },
            Task { status: Status::Someday, ..task(15, 0) },
            Task { trashed: Some(1), ..task(15, 0) },
        ] {
            assert_eq!(of_task(&with(t.clone()), &c, &t), None);
        }
    }

    #[test]
    fn a_note_with_a_time_reminds_like_a_task() {
        let c = at(12, 0);
        let note = Task { form: Form::Note, ..task(15, 0) };
        assert_eq!(of_task(&with(note.clone()), &c, &note), Some(at(15, 0).now));
        assert!(has_alarm(&with(note.clone()), &note));
        assert_eq!(words(&c, &note, at(15, 0).now), "Bạn đã hẹn xem lại ghi chú này.");
    }

    fn count(again: Again, day: &str, ahead: Option<u16>) -> Task {
        let count = Some(Count { again, ahead, ..Count::on(day.parse().unwrap()) });
        Task { id: "t".into(), created: Some(1), form: Form::Count, count, ..Task::default() }
    }

    /// Lúc nhắc, viết theo giờ Việt Nam.
    fn rings(t: &Task, c: &Clock) -> Option<(String, Minute)> {
        let then = Clock { now: of_task(&with(t.clone()), c, t)?, ..*c };
        Some((then.wall_day().to_string(), then.minute()))
    }

    #[test]
    fn a_countdown_reminds_some_days_before_at_nine_or_its_own_time() {
        let c = at(12, 0);
        let tet = count(Again::Lunar, "2024-02-10", Some(3));
        assert_eq!(rings(&tet, &c), Some(("2027-02-03".into(), 9 * 60)));
        assert_eq!(rings(&Task { time: Some(20 * 60), ..tet.clone() }, &c), Some(("2027-02-03".into(), 20 * 60)));
        assert_eq!(rings(&Task { time: Some(5 * 60), ..tet.clone() }, &c), Some(("2027-02-03".into(), 5 * 60)));
        assert_eq!(words(&c, &tet, of_task(&with(tet.clone()), &c, &tet).unwrap()), "Còn 3 ngày");
        assert_eq!(rings(&count(Again::Lunar, "2024-02-10", None), &c), None);
        assert_eq!(rings(&count(Again::Never, "2026-12-01", Some(0)), &c), None);
    }

    #[test]
    fn a_countdown_reminds_again_the_next_year() {
        let day = count(Again::Year, "2020-12-23", Some(0));
        assert_eq!(rings(&day, &at(8, 0)), Some(("2026-12-23".into(), 9 * 60)));
        assert_eq!(rings(&day, &at(9, 0)), Some(("2027-12-23".into(), 9 * 60)));
        // App ngủ dậy muộn vẫn thấy lời nhắc vừa lỡ.
        let found = between(&with(day), &at(12, 0), at(8, 0).now, at(12, 0).now);
        assert_eq!(found.iter().map(|r| r.at).collect::<Vec<_>>(), [at(9, 0).now]);
    }

    #[test]
    fn a_countdown_keeps_its_own_night_time() {
        let day = Task { time: Some(23 * 60 + 30), ..count(Again::Year, "2020-12-22", Some(0)) };
        assert_eq!(rings(&day, &at(1, 0)), Some(("2027-12-22".into(), 23 * 60 + 30)));
    }

    #[test]
    fn a_snoozed_countdown_rings_once_and_then_as_usual() {
        let day = Task { snoozed: Some(at(10, 0).now), ..count(Again::Year, "2020-12-23", Some(0)) };
        assert_eq!(rings(&day, &at(9, 5)), Some(("2026-12-23".into(), 10 * 60)));
        assert_eq!(rings(&day, &at(10, 0)), Some(("2027-12-23".into(), 9 * 60)));
    }

    #[test]
    fn the_bell_shows_only_when_a_reminder_is_set() {
        let has = |t: Task| has_alarm(&with(t.clone()), &t);
        assert!(has(task(15, 0)));
        assert!(!has(Task { remind: Some(Remind::Off), ..task(15, 0) }));
        assert!(!has(Task { time: None, ..task(15, 0) }));
        assert!(!has(Task { done_at: Some(1), ..task(15, 0) }));
        assert!(has(count(Again::Year, "2020-12-23", Some(7))));
        // Đếm ngày giữ lại ngày giờ từ hồi còn là việc, nhưng không nhắc theo chúng.
        assert!(!has(Task { count: count(Again::Year, "2020-12-23", None).count, form: Form::Count, ..task(15, 0) }));
    }

    #[test]
    fn steps_with_a_reminder_are_counted_on_their_card() {
        let mut data = with(Task { form: Form::Note, plan: None, ..task(15, 0) });
        let step = |id: &str, t: Task| Task { id: id.into(), parent: Some("t".into()), ..t };
        for s in [
            step("a", task(15, 0)),
            step("b", task(16, 0)),
            step("xong", Task { done_at: Some(1), ..task(15, 0) }),
            step("tắt", Task { remind: Some(Remind::Off), ..task(15, 0) }),
        ] {
            data.put(s.into());
        }
        assert_eq!(data.sub_alarms(&data.tasks["t"]), 2);
        let found = between(&data, &at(12, 0), at(12, 0).now, at(23, 0).now);
        assert_eq!(found.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn a_habit_card_tells_how_far_today_is() {
        let c = at(12, 0);
        let mut data = Data::default();
        data.put(Habit { id: "h".into(), name: "Uống nước".into(), daily_goal: 2, least: " một cốc ".into(), ..Habit::default() }.into());
        let face = habit_face(&data, &c, "h").unwrap();
        assert_eq!((face.title.as_str(), face.least.as_str(), face.is_full()), ("Uống nước", "Ít nhất: một cốc", false));
        let half = HabitFace { today: 1, ..face };
        assert_eq!((half.is_full(), half.news()), (false, "Hôm nay được 1/2 lần".into()));
        let full = HabitFace { today: 2, days: 3, ..half };
        assert_eq!((full.is_full(), full.news()), (true, "3 ngày rồi".into()));
    }

    #[test]
    fn a_step_reminds_until_it_or_its_task_is_finished() {
        let c = at(12, 0);
        let step = Task { id: "s".into(), parent: Some("t".into()), ..task(15, 0) };
        let mother = Task { id: "t".into(), created: Some(1), ..Task::default() };
        let rings = |mother: &Task, step: &Task| {
            let mut data = with(mother.clone());
            data.put(step.clone().into());
            between(&data, &c, c.now, c.now + DAY_MS)
        };
        assert_eq!(rings(&mother, &step), [Reminder { at: at(15, 0).now, what: What::Task, id: "s".into() }]);
        let early = Task { remind: Some(Remind::Before(10)), ..step.clone() };
        assert_eq!(rings(&mother, &early)[0].at, at(14, 50).now);

        let ends = |t: &Task| [Task { done_at: Some(1), ..t.clone() }, Task { status: Status::Someday, ..t.clone() }, Task { trashed: Some(1), ..t.clone() }];
        assert!(ends(&step).iter().all(|s| rings(&mother, s).is_empty()));
        assert!(ends(&mother).iter().all(|m| rings(m, &step).is_empty()));
    }

    #[test]
    fn a_habit_reminds_only_when_its_cue_is_a_time() {
        let c = at(6, 0);
        let mut data = Data::default();
        let habit = |id: &str, cue| Habit { id: id.into(), created: Some(1), cue: Some(cue), ..Habit::default() };
        data.put(habit("giờ", Cue::Time(vec![8 * 60])).into());
        data.put(habit("chữ", Cue::Text("pha cà phê".into())).into());
        let found = between(&data, &c, c.now, c.now + 12 * HOUR_MS);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].what, found[0].at), (What::Habit, at(8, 0).now));
    }

    #[test]
    fn the_card_says_when_a_task_is_due() {
        let clock = at(12, 0);
        let t = task(15, 0);
        assert_eq!(due_text(&clock, &t, at(15, 0).now), "15:00, đến giờ rồi");
        assert_eq!(due_text(&clock, &t, at(14, 50).now), "15:00, còn 10 phút");
        // Đã dời sang giờ khác.
        assert_eq!(due_text(&clock, &t, at(16, 0).now), "16:00, đến giờ rồi");
    }

    #[test]
    fn reminders_are_shown_one_at_a_time_and_answered_ones_are_skipped() {
        let clock = at(15, 0);
        let mut data = with(Task { title: "Vẽ".into(), ..task(15, 0) });
        data.put(Task { id: "xong".into(), done_at: Some(1), ..task(15, 0) }.into());
        let water = Habit { id: "nước".into(), created: Some(1), name: "Uống nước".into(), icon: "glass-water".into(), ..Habit::default() };
        data.put(water.into());
        let due = |what, id: &str| Reminder { at: clock.now, what, id: id.into() };
        let list = [due(What::Task, "xong"), due(What::Habit, "nước"), due(What::Task, "t"), due(What::Task, "đã xóa")];

        let first = card(&data, &clock, &list).unwrap();
        assert_eq!((first.title.as_str(), first.line.as_str(), first.more), ("Uống nước", "15:00, đến giờ rồi", 1));
        assert_eq!((first.go(), first.icon.unwrap().0), (Go::Habit("nước".into()), "glass-water".into()));
        let next = card(&data, &clock, &list[2..]).unwrap();
        assert_eq!((next.title.as_str(), next.line.as_str(), next.more, next.icon), ("Vẽ", "15:00, đến giờ rồi · Inbox", 0, None));
        assert_eq!(card(&data, &clock, &list[3..]), None);
    }

    #[test]
    fn an_answer_on_one_device_ends_the_reminder_on_the_others() {
        let c = at(15, 0);
        let r = |what, id: &str| Reminder { at: c.now, what, id: id.into() };
        let due = |t: Task| r(What::Task, "t").still_due(&with(t), &c);
        assert!(due(task(15, 0)));
        // Đóng thẻ, bấm Báo lại, hoặc dời việc sang giờ khác.
        assert!(!due(Task { heard: Some(c.now), ..task(15, 0) }));
        assert!(!due(Task { snoozed: Some(at(15, 10).now), ..task(15, 0) }));
        assert!(!due(task(17, 0)));
        // Lời nhắc sau lần trả lời đó thì vẫn hiện.
        assert!(due(Task { heard: Some(at(14, 0).now), ..task(15, 0) }));
        let year = count(Again::Year, "2020-12-23", Some(0));
        assert!(due(year.clone()) && !due(Task { heard: Some(c.now), ..year }));

        let mut data = water(0);
        assert!(r(What::Habit, "h").still_due(&data, &c));
        let h = Habit { heard: Some(c.now), snoozed: Some(at(15, 10).now + 23_000), ..data.habits["h"].clone() };
        data.put(h.into());
        assert!(!r(What::Habit, "h").still_due(&data, &c));
        // Báo lại nhắc đúng giây đã chọn, kể cả khi hai nhịp nền nằm trong cùng một phút.
        let again = at(15, 10).now + 23_000;
        let found = fresh(&data, &Clock { now: again, ..c }, again - 500, again);
        assert_eq!(found, [Reminder { at: again, what: What::Habit, id: "h".into() }]);
    }

    /// Uống nước 5 lần, nhắc lúc 14, 15, 17, 20 và 22 giờ, hôm nay đã uống `done` lần.
    fn water(done: usize) -> Data {
        let mut data = Data::default();
        let cue = Cue::times([14, 15, 17, 20, 22].map(|h| h * 60));
        data.put(Habit { id: "h".into(), created: Some(1), daily_goal: 5, cue, ..Habit::default() }.into());
        for i in 0..done {
            let day = at(12, 0).today();
            data.put(Completion { id: format!("c{i}"), created: Some(1), what: Did::Habit, of: "h".into(), day, ..Completion::default() }.into());
        }
        data
    }

    #[test]
    fn a_habit_with_many_times_reminds_at_each_one_still_needed() {
        let c = at(12, 0);
        let hours = |done| between(&water(done), &c, c.now, at(23, 0).now).iter().map(|r| (r.at - at(0, 0).now) / HOUR_MS).collect::<Vec<_>>();
        assert_eq!(hours(0), [14, 15, 17, 20, 22]);
        assert_eq!(hours(2), [17, 20, 22]);
        assert!(hours(5).is_empty());
    }

    #[test]
    fn every_habit_time_reminds_even_at_night() {
        let c = at(12, 0);
        let mut data = water(0);
        data.put(Habit { cue: Cue::times([22 * 60, 23 * 60 + 30, 6 * 60]), ..data.habits["h"].clone() }.into());
        let found = between(&data, &c, c.now, at(12, 0).now + DAY_MS);
        assert_eq!(found.iter().map(|r| r.at).collect::<Vec<_>>(), [at(22, 0).now, at(23, 30).now, at(6, 0).now + DAY_MS]);
    }

    #[test]
    fn two_weeks_ahead_has_every_day() {
        let c = at(12, 0);
        assert_eq!(between(&water(0), &c, c.now, c.now + 14 * DAY_MS).len(), 14 * 5);
    }

    #[test]
    fn waking_up_late_shows_only_the_last_missed_time() {
        let late = at(18, 0);
        assert_eq!(fresh(&water(0), &late, at(12, 0).now, late.now).iter().map(|r| r.at).collect::<Vec<_>>(), [at(17, 0).now]);
        // Đã làm đủ tính tới 17 giờ, hoặc đã sang ngày khác, thì thôi.
        assert!(fresh(&water(3), &late, at(12, 0).now, late.now).is_empty());
        let next = Clock { now: at(9, 0).now + DAY_MS, ..late };
        assert!(fresh(&water(0), &next, at(12, 0).now, next.now).is_empty());
    }
}
