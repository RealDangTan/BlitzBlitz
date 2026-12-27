//! Giữ việc trước mắt: đã làm một việc bao lâu, có chừng này thời gian thì làm gì, và chồng việc đang có những gì.

use crate::data::Data;
use crate::model::*;
use crate::rules::PICKS_A_DAY;
use crate::t;
use crate::time::*;
use crate::today::{by_priority, picks_on, today};
use std::cmp::Reverse;

/// Đếm xuôi không có đích, nên chia thời gian thành từng chặng chừng này phút để vẫn thấy mình đang tiến tới.
pub const FLOW_STEP: i64 = 10;
/// Mỗi hàng bấy nhiêu chặng, để một hàng đầy là tròn một tiếng.
const FLOW_ROW: i64 = 6;

/// Lượt làm đang mở, kể cả lúc tạm dừng. Giờ nghỉ thì không phải.
pub fn round(data: &Data) -> Option<&Pomo> {
    data.pomo_now().filter(|p| p.kind.is_work())
}

/// Việc nên làm kế: trọng tâm đầu tiên chưa xong, rồi việc của hôm nay, rồi việc từ hôm trước.
pub fn up_next(data: &Data, clock: &Clock) -> Option<Task> {
    let now = today(data, clock);
    [now.picks, now.due, now.rest, now.carried].into_iter().flatten().next()
}

/// Hôm nay đã làm việc này bao nhiêu phút, cộng mọi lượt. Việc xong rồi thì dừng ở lúc xong, dù lượt còn chạy tiếp.
pub fn minutes_today(data: &Data, clock: &Clock, task: &str) -> i64 {
    let day = clock.today();
    let until = data.tasks.get(task).and_then(|t| t.done_at).map_or(clock.now, |at| at.min(clock.now));
    let here = |p: &&Pomo| p.kind.is_work() && p.task.as_deref() == Some(task) && p.created.is_some_and(|at| clock.day_of(at) == day);
    data.pomos.values().filter(here).map(|p| p.worked(until)).sum::<Millis>() / MINUTE_MS
}

/// Chừng đó phút là bao nhiêu phần trăm của thời gian đã ước lượng. Làm lâu hơn ước lượng thì vẫn là 100.
pub fn filled(minutes: i64, effort: Effort) -> f64 {
    (minutes as f64 / f64::from(effort.minutes()) * 100.0).clamp(0.0, 100.0)
}

/// "42 phút", "2 giờ", "1 giờ 5 phút".
pub fn spent(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => t!("{m} phút", m),
        (h, 0) => t!("{h} giờ", h),
        (h, m) => t!("{h} giờ {m} phút", h, m),
    }
}

/// Từng chặng của lượt đếm xuôi đã đầy bao nhiêu phần trăm. Phía trước luôn còn ít nhất một chặng trống.
pub fn steps(minutes: i64) -> Vec<f64> {
    let full = minutes / FLOW_STEP;
    let many = (full / FLOW_ROW + 1) * FLOW_ROW;
    (0..many).map(|i| ((minutes - i * FLOW_STEP) as f64 / FLOW_STEP as f64 * 100.0).clamp(0.0, 100.0)).collect()
}

/// Trọng tâm hôm nay cho ba ô. Việc xong rồi vẫn đứng nguyên chỗ; chọn thêm quá ba thì nó mới nhường chỗ.
pub fn three(data: &Data, clock: &Clock) -> Vec<Task> {
    let picks = picks_on(data, clock.today());
    let seen = |t: &&Task| t.is_done() || data.is_active(t);
    let mut out: Vec<Task> = picks.iter().filter_map(|p| data.tasks.get(&p.task)).filter(seen).cloned().collect();
    while out.len() > PICKS_A_DAY {
        let Some(i) = out.iter().position(Task::is_done) else { break };
        out.remove(i);
    }
    out.truncate(PICKS_A_DAY);
    out
}

// ---- Có chừng này thời gian

/// Việc vừa với khoảng thời gian đang trống, nên làm nhất đứng đầu: dài đúng bằng khoảng đó rồi mới tới việc ngắn hơn, và
/// trong đó việc của hôm nay đứng trước. Việc dài hơn khoảng đang có, và việc đang làm rồi, thì không gợi ý.
pub fn fits(data: &Data, clock: &Clock, free: Effort) -> Vec<Task> {
    let day = clock.today();
    let now = today(data, clock);
    let groups = [&now.picks, &now.due, &now.rest, &now.carried];
    let group = |t: &Task| groups.iter().position(|l| l.iter().any(|x| x.id == t.id)).unwrap_or(groups.len());
    // Đã hẹn ngày khác, hoặc hẹn giờ mà hôm nay chưa tới giờ đó.
    let waits = |t: &Task| t.plan.is_some_and(|p| p.start > day || (p.covers(day) && t.time.is_some_and(|at| at > clock.minute())));
    let doing = round(data).and_then(|p| p.task.as_ref());
    let mut out: Vec<(_, Task)> = data
        .live_tasks()
        .filter(|t| data.is_active(t) && t.effort <= free && !waits(t) && doing != Some(&t.id))
        .map(|t| ((Reverse(t.effort), t.known_effort().is_none(), group(t)), t.clone()))
        .collect();
    out.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| by_priority(x, y)));
    out.into_iter().map(|(_, t)| t).collect()
}

/// Mức việc nhỏ nhất còn việc để bốc: 15 phút, hết thì tới 1 tiếng.
pub fn small(data: &Data) -> Vec<&Task> {
    let of = |effort| data.open_tasks().filter(|t| t.effort == effort).collect::<Vec<_>>();
    let quick = of(Effort::Quarter);
    if quick.is_empty() { of(Effort::Hour) } else { quick }
}

/// Vì sao chọn việc này: "Inbox, vừa đúng 15 phút", "Trọng tâm, khoảng 1 tiếng".
pub fn why(data: &Data, clock: &Clock, task: &Task, free: Effort) -> String {
    let picked = picks_on(data, clock.today()).iter().any(|p| p.task == task.id);
    let place = if picked { t!("Trọng tâm").to_owned() } else { data.place_name(task) };
    let size = task.effort.label();
    // Effort chưa ai chọn thì chỉ là con số mặc định, không nói chắc được.
    match task.known_effort() == Some(free) {
        true => t!("{place}, vừa đúng {size}", place, size),
        false => t!("{place}, khoảng {size}", place, size),
    }
}

// ---- Dừng ở đâu rồi

/// Lúc này nên hỏi hay nên nhắc lại chỗ đang làm dở.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Vừa ngừng tay mà việc chưa xong: hỏi lần sau bắt đầu từ đâu.
    Ask { round: Id, task: Id },
    /// Đã có lời dặn cho lần này: đưa lại nó.
    Back { task: Id },
}

impl Mark {
    pub fn task(&self) -> &str {
        match self {
            Mark::Ask { task, .. } | Mark::Back { task } => task,
        }
    }

    /// Người dùng gạt đi thì nhớ theo khóa này: câu hỏi thì theo lượt, lời dặn thì theo việc.
    pub fn key(&self) -> &str {
        match self {
            Mark::Ask { round, .. } => round,
            Mark::Back { task } => task,
        }
    }
}

/// `None` là đang làm bình thường, hoặc chẳng có gì dang dở.
pub fn mark(data: &Data) -> Option<Mark> {
    let Some(p) = data.pomo_now() else {
        let noted = data.live_tasks().filter(|t| data.is_active(t) && !t.next_from.is_empty());
        // Nhiều việc cùng có lời dặn thì lấy việc đụng tới gần nhất.
        let last = noted.max_by_key(|t| (t.touched_at, t.id.clone()))?;
        return Some(Mark::Back { task: last.id.clone() });
    };
    let t = data.tasks.get(p.task.as_ref()?).filter(|t| data.is_active(t))?;
    let (works, runs) = (p.kind.is_work(), p.ends.is_some());
    match t.next_from.is_empty() {
        // Đang nghỉ thì để yên, hết nghỉ mới đưa lại lời dặn.
        false => works.then(|| Mark::Back { task: t.id.clone() }),
        true => (!works || !runs).then(|| Mark::Ask { round: p.id.clone(), task: t.id.clone() }),
    }
}

// ---- Chồng việc

/// Chồng việc lúc này.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pile {
    /// Những việc đang chờ, bị ngắt trước đứng trước. Việc sẽ quay lại đầu tiên nằm cuối.
    pub waiting: Vec<Halt>,
    /// Thứ đang làm. Trống khi không có gì chen vào.
    pub now: Option<Halt>,
}

/// Việc đã xong hay đã xóa ở nơi khác thì tự rời khỏi chồng. Người dùng chạy lại đồng hồ của một việc đang chờ thì coi như
/// đã quay lại việc đó, những thứ chen vào sau nó cũng hết.
pub fn pile(data: &Data) -> Pile {
    let alive = |h: &&Halt| {
        h.ended.is_none() && h.task.as_ref().is_none_or(|id| data.tasks.get(id).is_some_and(|t| data.is_active(t)))
    };
    let open: Vec<&Halt> = data.halts.values().filter(alive).collect();
    let mut waiting: Vec<Halt> = open.iter().filter(|h| h.at.is_some()).map(|h| (*h).clone()).collect();
    waiting.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    let now = open.iter().filter(|h| h.at.is_none()).max_by_key(|h| (h.created, h.id.clone())).map(|h| (*h).clone());
    let runs = round(data).filter(|p| p.ends.is_some()).and_then(|p| p.task.as_ref());
    let again = runs.and_then(|id| waiting.iter().position(|h| h.task.as_ref() == Some(id)));
    match again {
        Some(i) => {
            let back = waiting.swap_remove(i);
            waiting.truncate(i);
            Pile { waiting, now: Some(back) }
        }
        None => Pile { waiting, now },
    }
}

/// Tên để hiện của một tầng. Là Task thì lấy tên đang có của Task.
pub fn halt_name(data: &Data, h: &Halt) -> String {
    let title = h.task.as_ref().and_then(|id| data.tasks.get(id)).map_or(&h.title, |t| &t.title);
    if title.is_empty() { t!("Việc chưa đặt tên").into() } else { title.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        s.parse().unwrap()
    }

    /// Trưa thứ Sáu 25/12/2026.
    fn noon() -> Clock {
        let c = Clock::new(0, 420);
        Clock { now: c.at(d("2026-12-25"), 720), ..c }
    }

    fn task(id: &str) -> Task {
        Task { id: id.into(), created: Some(1), title: id.into(), effort_chosen: true, ..Task::default() }
    }

    fn today_task(id: &str) -> Task {
        Task { plan: Some(Plan::on(d("2026-12-25"))), ..task(id) }
    }

    fn data(tasks: Vec<Task>) -> Data {
        let mut out = Data::default();
        tasks.into_iter().for_each(|t| out.put(t.into()));
        out
    }

    fn ids(list: &[Task]) -> Vec<&str> {
        list.iter().map(|t| t.id.as_str()).collect()
    }

    /// Một lượt làm việc bắt đầu cách đây `ago` phút, dài 25 phút, đang chạy.
    fn running(id: &str, task: &str, ago: i64) -> Pomo {
        let start = noon().now - ago * MINUTE_MS;
        let length = 25 * MINUTE_MS;
        let ends = Some(start + length);
        Pomo { id: id.into(), created: Some(start), task: Some(task.into()), round: 1, length, ends, left: length, ..Pomo::default() }
    }

    fn halt(id: &str, task: Option<&str>, at: Option<Millis>) -> Halt {
        Halt { id: id.into(), created: Some(1), title: id.into(), task: task.map(Into::into), at, ended: None }
    }

    #[test]
    fn the_next_task_is_a_pick_before_anything_else() {
        let clock = noon();
        let high = Task { priority: Priority::High, ..today_task("cao") };
        let mut all = data(vec![high, today_task("chọn")]);
        assert_eq!(up_next(&all, &clock).unwrap().id, "cao");
        all.put(Pick { id: "p".into(), created: Some(1), day: clock.today(), task: "chọn".into(), ..Pick::default() }.into());
        assert_eq!(up_next(&all, &clock).unwrap().id, "chọn");
        assert_eq!(up_next(&Data::default(), &clock), None);
    }

    #[test]
    fn time_on_a_task_adds_up_over_the_rounds_of_today() {
        let clock = noon();
        let mut all = data(vec![task("a")]);
        let whole = running("sáng", "a", 90);
        all.put(Pomo { ended: whole.ends, ..whole }.into());
        // Đã tạm dừng sau 7 phút.
        all.put(Pomo { ends: None, left: 18 * MINUTE_MS, ..running("dừng", "a", 40) }.into());
        all.put(running("đang chạy", "a", 10).into());
        all.put(running("việc khác", "b", 5).into());
        let old = running("hôm qua", "a", 24 * 60);
        all.put(Pomo { ended: old.ends, ..old }.into());
        all.put(Pomo { kind: PomoKind::Rest, ..running("nghỉ", "a", 3) }.into());
        assert_eq!(minutes_today(&all, &clock, "a"), 25 + 7 + 10);
        assert_eq!(minutes_today(&all, &clock, "không có"), 0);
    }

    #[test]
    fn a_finished_task_stops_counting() {
        let clock = noon();
        let mut all = data(vec![Task { done_at: Some(clock.now - 4 * MINUTE_MS), ..task("a") }]);
        all.put(running("lượt", "a", 10).into());
        assert_eq!(minutes_today(&all, &clock, "a"), 6);
    }

    #[test]
    fn the_bar_only_ever_fills_up() {
        assert_eq!([0, 30, 60, 300].map(|m| filled(m, Effort::Hour)), [0.0, 50.0, 100.0, 100.0]);
        assert_eq!([0, 42, 60, 65].map(spent), ["0 phút", "42 phút", "1 giờ", "1 giờ 5 phút"]);
    }

    #[test]
    fn counting_up_always_has_a_step_ahead() {
        assert_eq!(steps(0), [0.0; 6]);
        assert_eq!(steps(47), [100.0, 100.0, 100.0, 100.0, 70.0, 0.0]);
        let hour = steps(60);
        assert_eq!((hour.len(), hour[5], hour[6]), (12, 100.0, 0.0));
    }

    #[test]
    fn finished_picks_stay_until_a_fourth_needs_the_room() {
        let clock = noon();
        let done = |id: &str| Task { done_at: Some(1), ..task(id) };
        let mut all = data(vec![task("a"), done("b"), task("c"), task("d")]);
        let pick = |id: &str, order: f64| Pick { id: id.into(), created: Some(1), day: clock.today(), task: id.into(), order };
        for p in [pick("a", 0.0), pick("b", 1.0), pick("c", 2.0)] {
            all.put(p.into());
        }
        assert_eq!(ids(&three(&all, &clock)), ["a", "b", "c"]);
        all.put(pick("d", 3.0).into());
        assert_eq!(ids(&three(&all, &clock)), ["a", "c", "d"]);
    }

    #[test]
    fn a_free_quarter_gets_a_task_of_that_size() {
        let clock = noon();
        let hour = Task { effort: Effort::Hour, ..today_task("một tiếng") };
        let guess = Task { effort_chosen: false, ..today_task("chưa rõ") };
        let all = data(vec![hour, task("inbox"), guess, today_task("hôm nay")]);
        assert_eq!(ids(&fits(&all, &clock, Effort::Quarter)), ["hôm nay", "inbox", "chưa rõ"]);
        // Có một tiếng thì việc một tiếng đứng đầu, việc ngắn hơn vẫn là lựa chọn.
        assert_eq!(ids(&fits(&all, &clock, Effort::Hour)), ["một tiếng", "hôm nay", "inbox", "chưa rõ"]);
    }

    #[test]
    fn the_task_being_done_is_not_suggested_again() {
        let clock = noon();
        let mut all = data(vec![task("a"), task("b")]);
        all.put(running("lượt", "a", 1).into());
        assert_eq!(ids(&fits(&all, &clock, Effort::Quarter)), ["b"]);
    }

    #[test]
    fn a_task_with_its_own_time_is_not_suggested_early() {
        let clock = noon();
        let at = |id: &str, time| Task { time: Some(time), ..today_task(id) };
        let later = Task { plan: Some(Plan::on(d("2026-12-28"))), ..task("tuần sau") };
        let done = Task { done_at: Some(1), ..today_task("xong") };
        let all = data(vec![at("họp chiều", 900), at("đã tới giờ", 600), later, done]);
        assert_eq!(ids(&fits(&all, &clock, Effort::Quarter)), ["đã tới giờ"]);
    }

    #[test]
    fn the_reason_is_only_sure_when_the_effort_was_chosen() {
        let clock = noon();
        let (sure, guess) = (task("a"), Task { effort_chosen: false, ..task("b") });
        let mut all = data(vec![sure.clone(), guess.clone()]);
        assert_eq!(why(&all, &clock, &sure, Effort::Quarter), "Inbox, vừa đúng 15 phút");
        assert_eq!(why(&all, &clock, &guess, Effort::Quarter), "Inbox, khoảng 15 phút");
        assert_eq!(why(&all, &clock, &sure, Effort::Hour), "Inbox, khoảng 15 phút");
        all.put(Pick { id: "p".into(), created: Some(1), day: clock.today(), task: "a".into(), ..Pick::default() }.into());
        assert_eq!(why(&all, &clock, &sure, Effort::Quarter), "Trọng tâm, vừa đúng 15 phút");
    }

    #[test]
    fn stopping_asks_and_coming_back_reminds() {
        let ask = Some(Mark::Ask { round: "lượt".into(), task: "a".into() });
        let back = Some(Mark::Back { task: "a".into() });
        let see = |note: &str, p: Option<Pomo>| {
            let mut all = data(vec![Task { next_from: note.into(), ..task("a") }]);
            p.into_iter().for_each(|p| all.put(p.into()));
            mark(&all)
        };
        let run = running("lượt", "a", 5);
        let paused = Pomo { ends: None, ..run.clone() };
        let rest = Pomo { kind: PomoKind::Rest, ..run.clone() };
        assert_eq!([see("", Some(run.clone())), see("", Some(paused.clone())), see("", Some(rest.clone())), see("", None)], [None, ask.clone(), ask, None]);
        assert_eq!([see("nút", Some(run)), see("nút", Some(paused)), see("nút", Some(rest)), see("nút", None)], [back.clone(), back.clone(), None, back]);
    }

    #[test]
    fn a_finished_task_asks_nothing() {
        let mut all = data(vec![Task { next_from: "nút".into(), done_at: Some(1), ..task("a") }]);
        assert_eq!(mark(&all), None);
        all.put(Pomo { ends: None, ..running("lượt", "a", 5) }.into());
        assert_eq!(mark(&all), None);
    }

    #[test]
    fn the_pile_keeps_the_order_of_the_interruptions() {
        let mut all = data(vec![task("a"), Task { done_at: Some(1), ..task("xong") }]);
        for h in [halt("sau", None, Some(20)), halt("trước", Some("a"), Some(10)), halt("mất", Some("xong"), Some(15)), halt("đang", None, None)] {
            all.put(h.into());
        }
        all.put(Halt { ended: Some(30), ..halt("cũ", None, Some(5)) }.into());
        let names = |p: &Pile| p.waiting.iter().map(|h| h.id.clone()).collect::<Vec<_>>();
        let now = pile(&all);
        assert_eq!((names(&now), now.now.map(|h| h.id)), (vec!["trước".to_owned(), "sau".to_owned()], Some("đang".to_owned())));
        // Bấm chạy lại đồng hồ của việc đầu tiên: đã quay lại, không còn gì chờ.
        all.put(running("lượt", "a", 1).into());
        let now = pile(&all);
        assert_eq!((names(&now), now.now.map(|h| h.id)), (vec![], Some("trước".to_owned())));
    }

    #[test]
    fn a_floor_is_called_what_the_task_is_called_now() {
        let all = data(vec![Task { title: "Tên mới".into(), ..task("a") }]);
        assert_eq!(halt_name(&all, &halt("cũ", Some("a"), None)), "Tên mới");
        assert_eq!(halt_name(&all, &halt("Nghe điện thoại", None, None)), "Nghe điện thoại");
        assert_eq!(halt_name(&all, &Halt::default()), "Việc chưa đặt tên");
    }
}
