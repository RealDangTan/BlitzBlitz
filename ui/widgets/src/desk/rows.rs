//! Chữ và danh sách của các widget, tính từ dữ liệu. Không đụng tới trình duyệt.

use blitz_core::t;
use blitz_core::act::{Later, pomo_round};
use blitz_core::list::{View, lanes};
use blitz_core::time::weekday;
use blitz_core::today::{by_priority, picks_on, today};
use blitz_core::{Clock, Data, Habit, Id, Minute, Pomo, PomoKind, Task, fmt, habits};
use std::cmp::Reverse;

/// Bảng chọn việc hiện nhiều nhất bấy nhiêu việc mỗi nhóm; còn lại thì tìm bằng chữ.
const MOST: usize = 40;
/// Nhiều hơn chừng này thì bảng chọn việc có ô tìm.
const LONG: usize = 7;

/// "Thứ tư, 23/12", tên của thanh widget.
pub fn date_text(clock: &Clock) -> String {
    let day = clock.today();
    let name = fmt::weekday_long(weekday(day));
    let name = name.strip_prefix("Thứ ").map_or_else(|| name.to_owned(), |rest| format!("Thứ {}", rest.to_lowercase()));
    format!("{name}, {}", fmt::date(day, day))
}

/// Việc của hôm nay, đúng thứ tự của mục Hôm nay. Việc vừa xong vẫn đứng nguyên chỗ cũ, để thấy mình đã làm được gì
/// và bấm lại được khi lỡ tay. `late` là có cả việc từ hôm trước.
pub fn tasks(data: &Data, clock: &Clock, late: bool) -> Vec<Task> {
    let day = clock.today();
    let now = today(data, clock);
    let mut lists = [now.picks, now.due, now.rest, if late { now.carried } else { Vec::new() }];
    let picks: Vec<&str> = picks_on(data, day).iter().map(|p| p.task.as_str()).collect();
    let place = |id: &str| picks.iter().position(|p| *p == id);
    let done = data.live_tasks().filter(|t| t.is_done() && t.done_at.is_some_and(|at| clock.day_of(at) == day));
    for t in done {
        let list = match t.plan {
            _ if place(&t.id).is_some() => 0,
            _ if t.deadline.is_some_and(|d| d <= day) => 1,
            Some(p) if p.covers(day) => 2,
            Some(p) if p.end < day && late => 3,
            _ => continue,
        };
        lists[list].push(t.clone());
    }
    let [picks, due, rest, carried] = &mut lists;
    picks.sort_by_key(|t| place(&t.id));
    due.sort_by_key(|t| (t.deadline, Reverse(t.priority), t.time.unwrap_or(Minute::MAX)));
    rest.sort_by(by_priority);
    carried.sort_by_key(|t| (Reverse(t.priority), Reverse(t.plan.map(|p| p.end))));
    lists.concat()
}

/// Việc đang mở của Inbox, đúng thứ tự như trong app. Ghi chú và đếm ngày không có gì để tick nên không ở đây. `hold` là
/// những việc vừa tick, còn đứng lại một nhịp.
pub fn inbox(data: &Data, clock: &Clock, hold: &[Id]) -> Vec<Task> {
    let view = View { hold: hold.to_vec(), ..View::default() };
    lanes(data, clock, &view).into_iter().flat_map(|l| l.tasks).filter(Task::is_todo).collect()
}

/// Habit của hôm nay kèm số lần đã làm. `only_left` là chỉ lấy habit chưa đủ Daily goal.
pub fn habits_now(data: &Data, clock: &Clock, only_left: bool) -> Vec<(Habit, u32)> {
    let day = clock.today();
    let done = |h: &Habit| h.settled.is_none() && habits::is_full(data, h, day);
    data.live_habits()
        .into_iter()
        .filter(|h| habits::wants_today(data, h, clock) || (!only_left && done(h)))
        .map(|h| (h.clone(), habits::times_on(data, &h.id, day)))
        .collect()
}

/// Đồng hồ Pomodoro để vẽ.
#[derive(Clone, Debug, PartialEq)]
pub struct PomoView {
    /// `idle`, `work` hoặc `rest`.
    pub mode: &'static str,
    pub on: bool,
    /// "18:42"
    pub clock: String,
    /// Độ dài lượt tới khi chưa chạy, còn đang chạy thì là số phút còn lại, làm tròn lên.
    pub minutes: u16,
    /// Đã đi được bao nhiêu phần trăm.
    pub value: f64,
    /// "lượt 1/4"
    pub round: String,
    pub task: Option<Id>,
    /// Đang nghỉ mà việc vừa làm chưa xong: id của giờ nghỉ và của việc, để hỏi xong chưa.
    pub offer: Option<(Id, Id)>,
}

/// `now` chính xác tới giây. Đang chạy thì dừng ở 0:00 chờ phần nền sang lượt. `chosen` là độ dài vừa bấm, chưa kịp lưu.
pub fn pomo(data: &Data, now: &Clock, chosen: Option<u16>) -> PomoView {
    let text = |secs: i64| format!("{}:{:02}", secs / 60, secs % 60);
    let Some(p) = data.pomo_now() else {
        let minutes = chosen.unwrap_or_else(|| data.prefs().pomo_work);
        let round = t!("lượt {}/4", pomo_round(data, now));
        return PomoView { mode: "idle", on: false, clock: text(minutes as i64 * 60), minutes, value: 0.0, round, task: None, offer: None };
    };
    if p.kind == PomoKind::Flow {
        // Đếm xuôi không có đích: con số là đã làm bao lâu, vòng thì đầy dần theo từng 10 phút.
        let done = p.worked(now.now) / 1000;
        return PomoView {
            mode: "work",
            on: p.ends.is_some(),
            clock: text(done),
            minutes: (done / 60) as u16,
            value: (done % 600) as f64 / 6.0,
            round: t!("đếm xuôi").into(),
            offer: None,
            task: p.task.clone(),
        };
    }
    let left = p.ends.map_or(p.left, |e| e - now.now).max(0);
    let (left, full) = ((left + 999) / 1000, (p.length / 1000).max(1));
    PomoView {
        mode: if p.kind.is_work() { "work" } else { "rest" },
        on: p.ends.is_some(),
        clock: text(left),
        minutes: ((left + 59) / 60) as u16,
        value: ((full - left) as f64 / full as f64 * 1000.0).round().max(0.0) / 10.0,
        round: t!("lượt {}/4", p.round),
        offer: p.task.clone().filter(|id| !p.kind.is_work() && can_do(data, id)).map(|id| (p.id.clone(), id)),
        task: p.task.clone(),
    }
}

/// Việc này còn làm được trong một lượt Pomodoro.
pub fn can_do(data: &Data, id: &str) -> bool {
    data.tasks.get(id).is_some_and(|t| data.is_active(t))
}

/// Các việc để chọn cho một lượt Pomodoro, theo nhóm: trọng tâm, hôm nay, rồi Inbox. Có chữ trong `find` thì tìm cả ở nơi
/// khác, vì gõ đúng tên việc mà báo không thấy thì khó hiểu.
pub fn choices(data: &Data, clock: &Clock, late: bool, find: &str) -> Vec<(&'static str, Vec<Task>)> {
    let now = today(data, clock);
    let day = [now.due, now.rest, if late { now.carried } else { Vec::new() }].concat();
    let find = fmt::fold(find.trim());
    let seen = |t: &Task| now.picks.iter().chain(&day).any(|s| s.id == t.id);
    let mut left: Vec<Task> = data.live_tasks().filter(|t| data.is_active(t) && !seen(t)).cloned().collect();
    left.sort_by(by_priority);
    let (inbox, mut others): (Vec<Task>, Vec<Task>) = left.into_iter().partition(|t| data.folder_of(t).is_none());
    if find.is_empty() {
        others.clear();
    }
    let groups = [(t!("Trọng tâm"), now.picks), (t!("Hôm nay"), day), ("Inbox", inbox), (t!("Nơi khác"), others)];
    let fits = |t: &Task| find.split_whitespace().all(|word| fmt::fold(&t.title).contains(word));
    let cut = |(name, list): (&'static str, Vec<Task>)| (name, list.into_iter().filter(fits).take(MOST).collect::<Vec<_>>());
    groups.into_iter().map(cut).filter(|(_, list)| !list.is_empty()).collect()
}

/// Danh sách này dài tới mức cần ô tìm.
pub fn is_long(groups: &[(&'static str, Vec<Task>)]) -> bool {
    groups.iter().map(|(_, list)| list.len()).sum::<usize>() > LONG
}

/// "Nghỉ tay 5 phút nào!", cho giờ nghỉ vừa bắt đầu.
pub fn rest_text(rest: &Pomo) -> String {
    let minutes = rest.length / 60_000;
    t!("Nghỉ tay {minutes} phút nào!", minutes)
}

/// "Ừ, 16:00 mình nhắc.", hoặc "Ừ, mai mình nhắc.". `at` là giờ sẽ nhắc lại.
pub fn later_text(to: Later, at: Option<Clock>) -> String {
    match at {
        Some(at) if to != Later::Tomorrow => t!("Ừ, {} mình nhắc.", fmt::time(at.minute())),
        _ => t!("Ừ, mai mình nhắc.").into(),
    }
}

/// Ghi chú cao bao nhiêu để không mất chữ. Ngắn thì đúng cỡ của bản vẽ.
pub fn note_height(text: &str, linked: bool, font: f64) -> f64 {
    let (base, foot) = if linked { (176.0, 34.0) } else { (150.0, 0.0) };
    // Chữ đậm rộng trung bình gần nửa cỡ chữ. Tính dư một chút, thừa giấy hơn là mất chữ.
    let per_line = (178.0 / (font * 0.56)).floor().max(1.0) as usize;
    let lines: usize = text.split('\n').map(|l| l.chars().count().div_ceil(per_line).max(1)).sum();
    (lines as f64 * font * 1.3 + 42.0 + foot).ceil().max(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::time::add_days;
    use blitz_core::{Completion, Day, Form, Pick, Plan, Pomo, Priority};

    /// Trưa thứ Tư 23/12/2026.
    fn noon() -> Clock {
        let c = Clock::new(0, 420);
        Clock { now: c.at("2026-12-23".parse().unwrap(), 720), ..c }
    }

    fn task(id: &str, plan: Option<Day>) -> Task {
        Task { id: id.into(), created: Some(1), title: id.into(), plan: plan.map(Plan::on), ..Task::default() }
    }

    fn data(tasks: Vec<Task>) -> Data {
        let mut d = Data::default();
        tasks.into_iter().for_each(|t| d.put(t.into()));
        d
    }

    fn ids(list: &[Task]) -> Vec<&str> {
        list.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn a_finished_task_keeps_its_place_in_the_list() {
        let clock = noon();
        let day = clock.today();
        let first = Task { priority: Priority::High, time: Some(840), done_at: Some(clock.now), ..task("a", Some(day)) };
        let next = Task { priority: Priority::High, time: Some(900), ..task("b", Some(day)) };
        let d = data(vec![task("c", Some(day)), next, first]);
        assert_eq!(ids(&tasks(&d, &clock, true)), ["a", "b", "c"]);
    }

    #[test]
    fn picks_lead_and_older_tasks_come_last_or_not_at_all() {
        let clock = noon();
        let day = clock.today();
        let mut d = data(vec![
            Task { priority: Priority::High, ..task("cao", Some(day)) },
            task("chọn", Some(day)),
            task("cũ", Some(add_days(day, -3))),
            Task { deadline: Some(day), ..task("hạn", None) },
            task("mai", Some(add_days(day, 1))),
            // Xong hôm nay nhưng chưa từng xếp cho hôm nay.
            Task { done_at: Some(clock.now), ..task("khác", None) },
        ]);
        d.put(Pick { id: "p".into(), created: Some(1), day, task: "chọn".into(), ..Pick::default() }.into());
        assert_eq!(ids(&tasks(&d, &clock, true)), ["chọn", "hạn", "cao", "cũ"]);
        assert_eq!(ids(&tasks(&d, &clock, false)), ["chọn", "hạn", "cao"]);
    }

    #[test]
    fn notes_have_no_row_because_there_is_nothing_to_tick() {
        let clock = noon();
        let note = |id: &str, day| Task { form: Form::Note, ..task(id, day) };
        let d = data(vec![task("a", None), note("b", None), note("c", Some(clock.today()))]);
        assert_eq!(ids(&inbox(&d, &clock, &[])), ["a"]);
        assert!(tasks(&d, &clock, true).is_empty());
    }

    #[test]
    fn habits_follow_the_today_rules() {
        let clock = noon();
        let day = clock.today();
        let habit = |id: &str| Habit { id: id.into(), created: Some(1), name: id.into(), ..Habit::default() };
        let press = |id: &str, h: &str, ago: i64| Completion {
            id: id.into(),
            created: Some(1),
            what: blitz_core::model::Did::Habit,
            of: h.into(),
            day: add_days(day, -ago),
            ..Completion::default()
        };
        let mut d = Data::default();
        for h in [habit("còn"), habit("xong"), Habit { weekly_goal: Some(1), ..habit("đủ") }, Habit { settled: Some(day), ..habit("nếp") }, Habit { daily_goal: 3, ..habit("nước") }] {
            d.put(h.into());
        }
        for c in [press("1", "xong", 0), press("2", "đủ", 2), press("3", "nếp", 0), press("4", "nước", 0)] {
            d.put(c.into());
        }
        let names = |only: bool| habits_now(&d, &clock, only).into_iter().map(|(h, times)| (h.id, times)).collect::<Vec<_>>();
        assert_eq!(names(false), [("còn".to_owned(), 0), ("nước".to_owned(), 1), ("xong".to_owned(), 1)]);
        assert_eq!(names(true), [("còn".to_owned(), 0), ("nước".to_owned(), 1)]);
    }

    #[test]
    fn the_clock_counts_down_whole_seconds() {
        let clock = noon();
        let mut d = Data::default();
        assert_eq!(pomo(&d, &clock, None).clock, "25:00");
        assert_eq!(pomo(&d, &clock, None).round, "lượt 1/4");
        // Vừa bấm 45 phút, chưa kịp lưu.
        let v = pomo(&d, &clock, Some(45));
        assert_eq!((v.clock.as_str(), v.minutes), ("45:00", 45));
        let run = Pomo { id: "p".into(), created: Some(1), round: 2, length: 1_500_000, ends: Some(clock.now + 1_122_000), ..Pomo::default() };
        d.put(run.clone().into());
        let v = pomo(&d, &clock, Some(45));
        assert_eq!((v.mode, v.on, v.clock.as_str(), v.value, v.round.as_str()), ("work", true, "18:42", 25.2, "lượt 2/4"));
        assert_eq!(v.minutes, 19);
        // Hết giờ mà phần nền chưa kịp sang lượt.
        assert_eq!(pomo(&d, &Clock { now: clock.now + 2_000_000, ..clock }, None).clock, "0:00");
        d.put(Pomo { ends: None, left: 61_000, kind: PomoKind::Long, ..run }.into());
        let v = pomo(&d, &clock, None);
        assert_eq!((v.mode, v.on, v.clock.as_str()), ("rest", false, "1:01"));
    }

    #[test]
    fn the_rest_offers_the_task_just_worked_on_until_it_is_done() {
        let clock = noon();
        let mut d = data(vec![task("a", None)]);
        let run = |kind| Pomo { id: "p".into(), created: Some(1), kind, task: Some("a".into()), length: 300_000, ends: Some(clock.now + 1), ..Pomo::default() };
        d.put(run(PomoKind::Work).into());
        assert_eq!(pomo(&d, &clock, None).offer, None);
        d.put(run(PomoKind::Rest).into());
        assert_eq!(pomo(&d, &clock, None).offer, Some(("p".into(), "a".into())));
        d.put(Task { done_at: Some(clock.now), ..task("a", None) }.into());
        assert_eq!(pomo(&d, &clock, None).offer, None);
    }

    #[test]
    fn a_round_can_take_a_pick_then_today_then_the_inbox() {
        let clock = noon();
        let day = clock.today();
        let mut d = data(vec![
            task("Vẽ logo", Some(day)),
            task("Gọi điện", Some(day)),
            task("Mua đèn", None),
            Task { priority: Priority::High, ..task("Đọc sách", None) },
            Task { folder: Some("f".into()), ..task("Vẽ bìa", None) },
            Task { done_at: Some(clock.now), ..task("Xong rồi", Some(day)) },
        ]);
        d.put(blitz_core::Folder { id: "f".into(), created: Some(1), name: "Khách".into(), ..Default::default() }.into());
        d.put(Pick { id: "p".into(), created: Some(1), day, task: "Vẽ logo".into(), ..Pick::default() }.into());
        let show = |find: &str| choices(&d, &clock, true, find).into_iter().map(|(n, l)| format!("{n}: {}", ids(&l).join(", "))).collect::<Vec<_>>();
        assert_eq!(show(""), ["Trọng tâm: Vẽ logo", "Hôm nay: Gọi điện", "Inbox: Đọc sách, Mua đèn"]);
        // Tìm không dấu, và tìm cả ở nơi khác.
        assert_eq!(show("  ve "), ["Trọng tâm: Vẽ logo", "Nơi khác: Vẽ bìa"]);
        assert_eq!(show("den mua"), ["Inbox: Mua đèn"]);
        assert!(show("không có").is_empty());
        assert!(!is_long(&choices(&d, &clock, true, "")));
        for i in 0..60 {
            d.put(task(&format!("việc {i}"), None).into());
        }
        let all = choices(&d, &clock, true, "");
        assert!(is_long(&all) && all.last().unwrap().1.len() == MOST);
    }

    #[test]
    fn words_match_the_design() {
        let clock = noon();
        assert_eq!(date_text(&clock), "Thứ tư, 23/12");
        assert_eq!(date_text(&Clock { now: clock.now + 4 * 86_400_000, ..clock }), "Chủ nhật, 27/12");
        assert_eq!(later_text(Later::Hour, Some(Clock { now: clock.now + 4 * 3_600_000, ..clock })), "Ừ, 16:00 mình nhắc.");
        assert_eq!(later_text(Later::Tomorrow, Some(clock)), "Ừ, mai mình nhắc.");
        assert_eq!(rest_text(&Pomo { length: 9 * 60_000, ..Pomo::default() }), "Nghỉ tay 9 phút nào!");
    }

    #[test]
    fn the_inbox_lists_open_tasks_only_and_a_ticked_one_stays_for_a_moment() {
        let clock = noon();
        let d = data(vec![
            task("mở", None),
            task("có ngày", Some(clock.today())),
            Task { done_at: Some(clock.now), ..task("xong", None) },
            Task { trashed: Some(clock.now), ..task("xóa", None) },
            Task { parent: Some("mở".into()), ..task("con", None) },
            Task { form: Form::Note, ..task("ghi chú", None) },
            Task { form: Form::Count, ..task("đếm ngày", Some(clock.today())) },
        ]);
        let names = |hold: &[Id]| {
            let mut out: Vec<Id> = inbox(&d, &clock, hold).into_iter().map(|t| t.id).collect();
            out.sort();
            out
        };
        assert_eq!(names(&[]), ["có ngày", "mở"]);
        assert_eq!(names(&["xong".into()]), ["có ngày", "mở", "xong"]);
    }

    #[test]
    fn long_notes_grow_and_short_ones_keep_their_size() {
        assert_eq!(note_height("Hỏi quán: có ổ điện ở bàn cửa sổ không?", false, 18.0), 150.0);
        assert_eq!(note_height("Mua khung ảnh A4 cho góc vẽ", true, 18.0), 176.0);
        assert!(note_height(&"chữ ".repeat(60), false, 18.0) > 300.0);
        assert!(note_height("1\n2\n3\n4\n5\n6", false, 18.0) > 150.0);
    }
}
