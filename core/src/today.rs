//! Danh sách Today: việc gì hiện, theo thứ tự nào, và hôm nay nặng chừng nào.

use crate::t;
use crate::data::Data;
use crate::habits;
use crate::list::{Order, Place};
use crate::model::*;
use crate::rules::*;
use crate::time::*;
use std::cmp::Reverse;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Today {
    /// 1. Việc trọng tâm, theo thứ tự người dùng xếp.
    pub picks: Vec<Task>,
    /// 2. Việc có Deadline hôm nay hoặc đã qua.
    pub due: Vec<Task>,
    /// 3. Việc còn lại, theo Priority hoặc theo cách người dùng chọn ở Today.
    pub rest: Vec<Task>,
    /// 4. Việc từ hôm trước, gộp thành một dòng.
    pub carried: Vec<Task>,
    /// 5. Habit chưa làm hôm nay.
    pub habits: Vec<Habit>,
    /// Ghi chú có ngày là hôm nay, và đếm ngày rơi đúng hôm nay. Không phải việc nên không nằm trong [`Today::count`].
    pub notes: Vec<Task>,
    pub load: Load,
}

impl Today {
    /// Số việc chưa xong, cho con số cạnh mục Hôm nay ở dock.
    pub fn count(&self) -> usize {
        self.picks.len() + self.due.len() + self.rest.len() + self.carried.len()
    }
}

/// Tổng Effort của một ngày.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Load {
    pub hours: f64,
    /// Có việc mà Effort chỉ là mặc định, nên tổng có thể còn cao hơn.
    pub unsure: bool,
    pub full: bool,
}

impl Load {
    /// "Khoảng 5 tiếng +", hoặc "Khoảng 13 tiếng. Việc nào chờ được?". Không có việc gì thì trống.
    pub fn text(&self) -> String {
        if self.hours <= 0.0 {
            return String::new();
        }
        let hours = self.hours.round().max(1.0);
        let plus = if self.unsure { " +" } else { "" };
        let ask = if self.full { t!(". Việc nào chờ được?") } else { "" };
        t!("Khoảng {hours} tiếng{plus}{ask}", hours, plus, ask)
    }
}

/// Deadline đủ gần để việc này vào Today.
pub fn deadline_near(t: &Task, today: Day) -> bool {
    let ahead = if t.effort.is_big() { DEADLINE_NEAR_BIG } else { DEADLINE_NEAR };
    t.deadline.is_some_and(|d| days_between(today, d) <= ahead)
}

/// Việc trễ: đang mở và Deadline đã qua. Planned date đã qua thì không phải là trễ.
pub fn is_late(t: &Task, today: Day) -> bool {
    t.is_open() && t.deadline.is_some_and(|d| d < today)
}

pub fn picks_on(data: &Data, day: Day) -> Vec<&Pick> {
    let mut picks: Vec<&Pick> = data.picks.values().filter(|p| p.day == day).collect();
    picks.sort_by(|a, b| a.order.total_cmp(&b.order));
    picks
}

/// Gợi ý để Pick: Pick chưa xong của hôm qua đứng đầu, rồi các việc trong Today.
pub fn pick_ideas(data: &Data, clock: &Clock) -> Vec<Task> {
    let day = clock.today();
    let taken: Vec<&str> = picks_on(data, day).iter().map(|p| p.task.as_str()).collect();
    let mut out: Vec<Task> = Vec::new();
    let mut add = |t: &Task| {
        if t.is_open() && !taken.contains(&t.id.as_str()) && !out.iter().any(|x| x.id == t.id) {
            out.push(t.clone());
        }
    };
    picks_on(data, add_days(day, -1)).iter().filter_map(|p| data.tasks.get(&p.task)).for_each(&mut add);
    let now = today(data, clock);
    now.due.iter().chain(&now.rest).chain(&now.carried).for_each(&mut add);
    out
}

pub fn today(data: &Data, clock: &Clock) -> Today {
    let day = clock.today();
    let mut out = Today { load: load(data, day), ..Today::default() };
    let picks = picks_on(data, day);
    out.picks = picks.iter().filter_map(|p| data.tasks.get(&p.task)).filter(|t| data.is_active(t)).cloned().collect();
    for t in data.tasks.values().filter(|t| data.is_active(t)) {
        if picks.iter().any(|p| p.task == t.id) {
            continue;
        }
        let planned = t.plan.is_some_and(|p| p.covers(day));
        let carried = t.plan.is_some_and(|p| p.end < day);
        if t.deadline.is_some_and(|d| d <= day) {
            out.due.push(t.clone());
        } else if planned || (deadline_near(t, day) && !carried) {
            out.rest.push(t.clone());
        } else if carried {
            out.carried.push(t.clone());
        }
    }
    out.notes = data
        .tasks
        .values()
        .filter(|t| !t.is_todo() && data.is_shown(t) && t.dated(day).is_some_and(|p| p.covers(day)))
        .cloned()
        .collect();
    out.notes.sort_by(by_priority);
    out.due.sort_by_key(|t| (t.deadline, Reverse(t.priority), t.time.unwrap_or(Minute::MAX)));
    let order = Order::of(data, &Place::Today);
    if !order.is_default() {
        out.due.sort_by(|a, b| order.cmp(a, b));
    }
    out.rest.sort_by(|a, b| order.cmp_today(a, b));
    out.carried.sort_by_key(|t| (Reverse(t.priority), Reverse(t.plan.map(|p| p.end))));
    out.habits = data
        .live_habits()
        .into_iter()
        .filter(|h| habits::wants_today(data, h, clock))
        .cloned()
        .collect();
    out
}

/// Thứ tự mặc định của mọi danh sách: Priority cao trước, có giờ thì theo giờ, rồi tới thứ tự tay.
pub fn by_priority(a: &Task, b: &Task) -> std::cmp::Ordering {
    let key = |t: &Task| (Reverse(t.priority), t.time.unwrap_or(Minute::MAX));
    key(a).cmp(&key(b)).then(a.order.total_cmp(&b.order)).then_with(|| a.id.cmp(&b.id))
}

/// Cộng Effort của mọi việc có `day` trong Planned date, kể cả việc đã xong trong ngày đó.
pub fn load(data: &Data, day: Day) -> Load {
    let mut out = Load::default();
    let mut left = 0;
    let counted = |t: &Task| {
        t.is_todo() && t.trashed.is_none() && t.status == Status::Open && t.plan.is_some_and(|p| p.covers(day))
    };
    for t in data.tasks.values().filter(|t| counted(t)) {
        // Task và Sub-task cùng nằm trong ngày thì chỉ cộng Task.
        if t.parent.as_ref().and_then(|p| data.tasks.get(p)).is_some_and(&counted) {
            continue;
        }
        let done_elsewhere = t.done_at.is_some()
            && data.completions.get(&completion_id(&t.id)).is_none_or(|c| c.day != day);
        if done_elsewhere {
            continue;
        }
        out.hours += t.effort.hours() / t.plan.map_or(1, |p| p.days()) as f64;
        out.unsure |= t.known_effort().is_none();
        left += t.done_at.is_none() as usize;
    }
    out.full = out.hours > FULL_DAY_HOURS && left >= 2;
    out
}

pub fn completion_id(task: &str) -> Id {
    format!("c-{task}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    /// Trưa thứ Sáu 25/12/2026, như các ví dụ trong development-note.
    fn friday() -> Clock {
        let c = Clock::new(0, 420);
        Clock { now: c.at(d("2026-12-25"), 720), ..c }
    }

    fn data(tasks: &[Task]) -> Data {
        let mut out = Data::default();
        for (i, t) in tasks.iter().enumerate() {
            out.put(Task { id: format!("t{i}"), created: Some(1), ..t.clone() }.into());
        }
        out
    }

    fn planned(a: &str, b: &str) -> Task {
        Task { plan: Some(Plan::span(d(a), d(b))), effort_chosen: true, ..Task::default() }
    }

    fn due(day: &str, effort: Effort) -> Task {
        Task { deadline: Some(d(day)), effort, effort_chosen: true, ..Task::default() }
    }

    /// Nằm ở nhóm nào của Today: 2, 3, 4, hoặc 0 khi không có mặt.
    fn group(t: Task, clock: Clock) -> u8 {
        let now = today(&data(&[t]), &clock);
        match (now.due.len(), now.rest.len(), now.carried.len()) {
            (1, 0, 0) => 2,
            (0, 1, 0) => 3,
            (0, 0, 1) => 4,
            _ => 0,
        }
    }

    #[test]
    fn who_is_in_today() {
        assert_eq!(group(planned("2026-12-24", "2026-12-27"), friday()), 3);
        assert_eq!(group(planned("2026-12-24", "2026-12-24"), friday()), 4);
        assert_eq!(group(due("2026-12-27", Effort::Hour), friday()), 0);
        let saturday = Clock { now: friday().now + DAY_MS, ..friday() };
        assert_eq!(group(due("2026-12-27", Effort::Hour), saturday), 3);
        assert_eq!(group(due("2026-12-28", Effort::HalfDay), friday()), 3);
        let both = Task { deadline: Some(d("2026-12-24")), ..planned("2026-12-23", "2026-12-23") };
        assert_eq!(group(both.clone(), friday()), 2);
        assert!(is_late(&both, friday().today()));
        assert!(!is_late(&planned("2026-12-24", "2026-12-24"), friday().today()));
    }

    #[test]
    fn notes_and_countdowns_of_today_are_shown_but_never_counted() {
        let note = |day| Task { form: Form::Note, effort: Effort::FullDay, deadline: Some(d("2026-12-20")), ..planned(day, day) };
        let count = |day| Task { form: Form::Count, count: Some(Count { again: Again::Year, ..Count::on(d(day)) }), ..Task::default() };
        let mut all = data(&[note("2026-12-25"), note("2026-12-24"), count("2001-12-25"), count("2001-12-26")]);
        all.put(Pick { id: "p".into(), created: Some(1), task: "t0".into(), day: d("2026-12-25"), order: 0.0 }.into());
        let now = today(&all, &friday());
        assert_eq!(now.notes.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["t0", "t2"]);
        assert_eq!((now.count(), now.picks.len(), now.load), (0, 0, Load::default()));
        assert!(pick_ideas(&all, &friday()).is_empty());
        assert!(!is_late(&all.tasks["t0"], friday().today()));
    }

    #[test]
    fn a_step_of_a_note_is_work_like_any_other() {
        let note = Task { form: Form::Note, effort: Effort::FullDay, ..planned("2026-12-25", "2026-12-25") };
        let mut all = data(&[note]);
        let sub = Task { id: "s".into(), created: Some(1), parent: Some("t0".into()), effort: Effort::Hour, ..planned("2026-12-25", "2026-12-25") };
        all.put(sub.into());
        let now = today(&all, &friday());
        assert_eq!((now.rest.len(), now.count(), now.load.hours), (1, 1, 1.0));
    }

    #[test]
    fn two_in_the_morning_still_shows_friday() {
        let c = friday();
        let late = Clock { now: c.at(d("2026-12-26"), 120), ..c };
        assert_eq!(group(planned("2026-12-25", "2026-12-25"), late), 3);
    }

    #[test]
    fn someday_and_dropped_are_never_in_today() {
        for status in [Status::Someday, Status::Dropped] {
            assert_eq!(group(Task { status, ..planned("2026-12-25", "2026-12-25") }, friday()), 0);
        }
    }

    #[test]
    fn the_day_adds_up() {
        let on = |effort| Task { effort, ..planned("2026-12-25", "2026-12-25") };
        let q = on(Effort::Quarter);
        let heavy = data(&[on(Effort::FullDay), on(Effort::HalfDay), q.clone(), q.clone(), q]);
        assert_eq!(load(&heavy, d("2026-12-25")).text(), "Khoảng 13 tiếng. Việc nào chờ được?");
        assert_eq!(load(&data(&[on(Effort::FullDay)]), d("2026-12-25")).text(), "Khoảng 8 tiếng");
        let long = Task { effort: Effort::FullDay, ..planned("2026-12-24", "2026-12-27") };
        assert_eq!(load(&data(&[long]), d("2026-12-25")).hours, 2.0);
        let guess = Task { effort_chosen: false, ..on(Effort::HalfDay) };
        assert_eq!(load(&data(&[guess, on(Effort::Hour)]), d("2026-12-25")).text(), "Khoảng 5 tiếng +");
    }

    #[test]
    fn a_task_and_its_sub_task_count_once() {
        let mut all = data(&[Task { effort: Effort::Hour, ..planned("2026-12-25", "2026-12-25") }]);
        let sub = Task { id: "s".into(), created: Some(1), parent: Some("t0".into()), ..planned("2026-12-25", "2026-12-25") };
        all.put(sub.into());
        assert_eq!(load(&all, d("2026-12-25")).hours, 1.0);
    }
}
