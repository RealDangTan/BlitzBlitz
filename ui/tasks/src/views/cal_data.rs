//! Phần tính của lịch: việc nào lên lịch, sang trang nào, kéo cạnh tới đâu. Không biết gì về màn hình.
use crate::prelude::*;
use blitz_core::list::{Filter, Place, Sort};
use blitz_core::time::{add_days, add_months, days_between};
use blitz_core::today::completion_id;
use blitz_core::{Form, Task, fmt};
use chrono::Datelike;

/// Điều người dùng đang chọn, đủ để biết việc nào lên lịch.
#[derive(Clone, PartialEq)]
pub struct Pick {
    pub place: Place,
    pub sort: Sort,
    pub filter: Filter,
    pub hold: Vec<Id>,
}

impl Pick {
    fn at(&self, d: &Data, t: &Task) -> bool {
        match &self.place {
            Place::All | Place::Today => true,
            place => d.folder_of(t) == place.folder(),
        }
    }

    /// Việc đang mở, đã lọc và xếp, kèm những ghi chú đã có ngày. Lịch ở mục Hôm nay hiện mọi việc, vì lịch vốn đã nói rõ
    /// ngày nào.
    pub fn open(&self, d: &Data, clock: &Clock) -> Vec<Task> {
        let sunday = d.prefs().sunday_first;
        let held = |t: &Task| self.hold.contains(&t.id);
        let mine = |t: &&Task| t.parent.is_none() && self.at(d, t) && (held(t) || (on_calendar(d, t) && self.filter.hit(t, clock, sunday)));
        let mut list: Vec<Task> = d.live_tasks().filter(mine).cloned().collect();
        list.sort_by(|a, b| self.sort.cmp(a, b));
        list
    }

    /// Việc đã xong, mỗi việc nằm ở hôm nó xong.
    fn past(&self, d: &Data, clock: &Clock) -> Vec<CalLine> {
        let mut list: Vec<((i64, f64), CalLine)> = d
            .live_tasks()
            .filter(|t| t.is_done() && t.parent.is_none() && self.at(d, t) && !self.hold.contains(&t.id))
            .filter_map(|t| {
                let at = t.done_at?;
                let day = d.completions.get(&completion_id(&t.id)).map_or_else(|| clock.day_of(at), |c| c.day);
                Some(((at, t.order), CalLine { done: true, past: true, tip: t.title.clone(), plan: Plan::on(day), time: None, until: None, ..line(d, clock.today(), t) }))
            })
            .collect();
        // Xong cùng lúc thì theo thứ tự trong Section.
        list.sort_by(|((a, x), _), ((b, y), _)| a.cmp(b).then(x.total_cmp(y)));
        list.into_iter().map(|(_, l)| l).collect()
    }

    /// Mọi dòng của lịch. `past` là kèm cả việc đã xong, dùng cho lịch ngày và lịch năm.
    pub fn lines(&self, d: &Data, clock: &Clock, past: bool) -> Vec<CalLine> {
        let today = clock.today();
        let mut out = vec![];
        for t in self.open(d, clock) {
            if t.form == Form::Count {
                out.extend(event(&t, today));
                continue;
            }
            if t.plan.is_some() {
                out.push(line(d, today, &t));
            }
            // Hạn trùng ngày cuối của việc thì chính thanh của việc đã nói rồi.
            if let Some(due) = t.deadline.filter(|due| t.plan.is_none_or(|p| p.end != *due)) {
                let tip = t!("Hạn chót: {}", t.title);
                out.push(CalLine { due: true, plan: Plan::on(due), time: None, until: None, tip, ..line(d, today, &t) });
            }
        }
        if past {
            out.extend(self.past(d, clock));
        }
        out
    }
}

/// Ghi chú chưa có ngày thì thôi: nó không phải việc đang chờ được xếp lịch.
fn on_calendar(d: &Data, t: &Task) -> bool {
    d.is_shown(t) && (t.form != Form::Note || t.plan.is_some())
}

/// Màu của một việc là màu Section của nó. Ghi chú và đếm ngày có màu riêng.
pub fn hue_of(d: &Data, t: &Task) -> Word {
    if !t.is_todo() {
        return t.paper().as_str();
    }
    d.section_of(t).and_then(|s| d.sections.get(s)).map_or("gray", |s| s.hue.as_str())
}

fn line(d: &Data, today: Day, t: &Task) -> CalLine {
    let when = fmt::when(t, today);
    CalLine {
        tip: if when.is_empty() { t.title.clone() } else { format!("{}, {when}", t.title) },
        hue: hue_of(d, t),
        pr: t.priority.as_str(),
        effort: t.effort,
        time: t.time,
        until: t.until,
        done: t.is_done(),
        icon: if t.form == Form::Note { "sticky-note".into() } else { String::new() },
        ..CalLine::new(t.id.clone(), t.title.clone(), t.plan.unwrap_or(Plan::on(today)))
    }
}

/// Một đếm ngày trên lịch: lần sắp tới của nó, mang icon và màu của chính nó. Đã qua hẳn thì không còn chỗ trên lịch.
fn event(t: &Task, today: Day) -> Option<CalLine> {
    let (count, plan) = (t.counting()?, t.dated(today)?);
    Some(CalLine {
        tip: format!("{}: {}", t.title, t.reading(today)?.text()),
        icon: count_icon(&count.icon).into(),
        hue: t.paper().as_str(),
        fixed: true,
        ..CalLine::new(t.id.clone(), t.title.clone(), plan)
    })
}

/// Ngày đầu của tháng chứa `day`. Tháng này thì là hôm nay, nên trả `None`.
pub fn month_at(day: Day, today: Day) -> Option<Day> {
    let first = day.with_day(1)?;
    (first.year(), first.month()).ne(&(today.year(), today.month())).then_some(first)
}

/// Bấm mũi tên trái (`k` là -1) hoặc phải (1).
pub fn step(span: Span, at: Day, today: Day, k: i32) -> Option<Day> {
    match span {
        Span::Day => Some(add_days(at, k as i64)).filter(|d| *d != today),
        Span::Month => month_at(add_months(at.with_day(1).unwrap_or(at), k), today),
        Span::Year => Some(at.year() + k).filter(|y| *y != today.year()).and_then(|y| Day::from_ymd_opt(y, 1, 1)),
    }
}

/// Đang xem chỗ khác, không phải hôm nay, tháng này hay năm nay.
pub fn is_off(span: Span, at: Day, today: Day) -> bool {
    match span {
        Span::Day => at != today,
        Span::Month => (at.year(), at.month()) != (today.year(), today.month()),
        Span::Year => at.year() != today.year(),
    }
}

pub fn title(span: Span, at: Day, today: Day, phone: bool) -> String {
    let (y, m, same) = (at.year(), at.month(), at.year() == today.year());
    match (span, phone) {
        (Span::Day, true) => format!("{}, {}", fmt::weekday_short(blitz_core::time::weekday(at)), dm(at)),
        (Span::Day, false) if same => format!("{}, {}", weekday_name(at), dm(at)),
        (Span::Day, false) => format!("{}, {}/{y}", weekday_name(at), dm(at)),
        (Span::Month, true) if same => fmt::month_name(m).into(),
        (Span::Month, true) => if blitz_core::lang::english() { format!("{:.3} {y}", fmt::month_name(m)) } else { format!("Thg {m}, {y}") },
        (Span::Month, false) => t!("{}, {}", fmt::month_name(m), y),
        (Span::Year, true) => y.to_string(),
        (Span::Year, false) => t!("Năm {y}", y),
    }
}

/// Tên một ngày trên đầu danh sách của điện thoại: "Hôm nay, 24/12".
pub fn day_title(day: Day, today: Day) -> String {
    let name = match days_between(today, day) {
        0 => t!("Hôm nay"),
        1 => t!("Ngày mai"),
        -1 => t!("Hôm qua"),
        _ => weekday_name(day),
    };
    format!("{name}, {}", dm(day))
}

/// Lịch năm xếp mấy cột tháng, và cao ít nhất bao nhiêu px. Khung vừa vừa mà không có cột bên thì 6 x 2 để thấy hết một lượt.
pub fn year_fit(w: f64) -> (usize, f64) {
    let side = crate::screen::fit::calendar_side(w);
    let cols = if !side && w >= 820.0 { 6 } else { 4 };
    let used = if side { 336.0 + 84.0 } else { 80.0 + 18.0 * (cols - 1) as f64 };
    let one = ((w - used) / cols as f64).min(264.0);
    let tall = (12 / cols) as f64 * (74.0 + 6.0 * (one - 18.0) / 7.0);
    (cols, tall.ceil() + if side { 40.0 } else { 74.0 })
}

/// Mỗi ngày của năm có bao nhiêu việc, không tính đếm ngày, từ 1/1 tới 31/12.
pub fn year_log(year: i32, lines: &[CalLine]) -> Vec<DayLoad> {
    let (Some(first), Some(last)) = (Day::from_ymd_opt(year, 1, 1), Day::from_ymd_opt(year, 12, 31)) else { return vec![] };
    let mut out = vec![DayLoad::default(); days_between(first, last) as usize + 1];
    // Lịch năm đếm việc đã làm và sẽ làm, nên ghi chú và đếm ngày không tính.
    for t in lines.iter().filter(|t| !t.due && t.icon.is_empty() && t.plan.start <= last && t.plan.end >= first) {
        let (from, to) = (days_between(first, t.plan.start.max(first)), days_between(first, t.plan.end.min(last)));
        for day in &mut out[from as usize..=to as usize] {
            day.count += 1;
            day.did += t.done as usize;
            // Thẻ chỉ đọc ba tên đầu.
            if day.names.len() < 3 {
                day.names.push(t.title.clone());
            }
        }
    }
    out
}

/// Giờ sẽ nhận khi thả ở nấc `m`: việc đã có giờ thì dời đúng đoạn vừa kéo, chưa có giờ thì lấy giờ dưới con trỏ.
pub fn hour_at(old: Option<Minute>, from: Option<i64>, m: i64) -> Minute {
    let at = old.zip(from).map_or(m, |(old, from)| old as i64 + m - from);
    ((at as f64 / 15.0).round() as i64 * 15).clamp(0, 1425) as Minute
}

/// Ngày và giờ của một việc trong lúc kéo cạnh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub plan: Plan,
    pub time: Option<Minute>,
    pub until: Option<Minute>,
}

impl Reach {
    pub fn of(t: &Task) -> Option<Reach> {
        Some(Reach { plan: t.plan?, time: t.time, until: t.until })
    }

    /// Giờ kết thúc đang thấy trên lịch: do người dùng kéo, hoặc theo Effort.
    pub fn till(&self, effort: Effort) -> Minute {
        let from = self.time.unwrap_or_default();
        self.until.unwrap_or((from + effort.minutes()).min(1440))
    }

    /// Kéo cạnh trái hoặc phải tới ngày `to`. Không cạnh nào vượt qua cạnh kia.
    pub fn to_day(self, edge: Edge, to: Day) -> Reach {
        let Plan { start, end } = self.plan;
        let plan = if edge == Edge::Left { Plan { start: to.min(end), end } } else { Plan { start, end: to.max(start) } };
        Reach { plan, ..self }
    }

    /// Kéo cạnh trên hoặc dưới tới phút `to`. Việc ngắn nhất là một nấc 15 phút.
    pub fn to_minute(self, edge: Edge, to: i64, effort: Effort) -> Reach {
        let (from, till) = (self.time.unwrap_or_default() as i64, self.till(effort) as i64);
        let (from, till) = if edge == Edge::Top { (to.min(till - 15).max(0), till) } else { (from, to.max(from + 15).min(1440)) };
        Reach { time: Some(from as Minute), until: Some(till as Minute), ..self }
    }

    /// Chữ đi theo con trỏ.
    pub fn text(&self, edge: Edge, today: Day) -> String {
        match (edge, self.time, self.until) {
            (Edge::Left | Edge::Right, ..) | (_, None, _) => fmt::plan(self.plan, today),
            (_, Some(a), Some(b)) => format!("{} – {}", fmt::time(a), fmt::time(b)),
            (_, Some(a), None) => fmt::time(a),
        }
    }
}

/// Việc của một ngày trên điện thoại: việc nhiều ngày trước, rồi theo giờ, rồi việc không có giờ.
pub fn day_order(lines: &[CalLine], day: Day) -> Vec<CalLine> {
    let mut list: Vec<CalLine> = lines.iter().filter(|t| t.plan.covers(day)).cloned().collect();
    list.sort_by_key(|t| if t.long() { -1 } else { t.time.map_or(1500, i64::from) });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> Day {
        Day::from_ymd_opt(2026, m, day).unwrap()
    }
    const TODAY: (u32, u32) = (12, 24);

    #[test]
    fn stepping_back_to_now_forgets_the_chosen_day() {
        let now = d(TODAY.0, TODAY.1);
        assert_eq!(step(Span::Day, d(12, 25), now, -1), None);
        assert_eq!(step(Span::Month, d(11, 1), now, 1), None);
        assert_eq!(step(Span::Month, now, now, 1), Day::from_ymd_opt(2027, 1, 1));
        assert_eq!(step(Span::Year, Day::from_ymd_opt(2027, 1, 1).unwrap(), now, -1), None);
    }

    #[test]
    fn titles_name_the_year_only_when_it_is_not_this_one() {
        let now = d(12, 24);
        let next = Day::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(title(Span::Day, now, now, false), "Thứ năm, 24/12");
        assert_eq!(title(Span::Day, next, now, false), "Thứ ba, 5/1/2027");
        assert_eq!(title(Span::Month, now, now, true), "Tháng 12");
        assert_eq!(title(Span::Month, next, now, true), "Thg 1, 2027");
        assert_eq!(day_title(d(12, 25), now), "Ngày mai, 25/12");
    }

    #[test]
    fn no_edge_can_be_pulled_past_the_other() {
        let r = Reach { plan: Plan::span(d(12, 20), d(12, 23)), time: None, until: None };
        assert_eq!(r.to_day(Edge::Left, d(12, 30)).plan, Plan::on(d(12, 23)));
        assert_eq!(r.to_day(Edge::Right, d(12, 25)).plan, Plan::span(d(12, 20), d(12, 25)));
        assert_eq!(r.to_day(Edge::Right, d(12, 1)).plan, Plan::on(d(12, 20)));
    }

    #[test]
    fn pulling_an_hour_edge_keeps_at_least_fifteen_minutes() {
        let r = Reach { plan: Plan::on(d(12, 24)), time: Some(600), until: None };
        assert_eq!(r.to_minute(Edge::Bottom, 540, Effort::Hour).until, Some(615));
        assert_eq!(r.to_minute(Edge::Bottom, 2000, Effort::Hour).until, Some(1440));
        let up = r.to_minute(Edge::Top, 700, Effort::Hour);
        assert_eq!((up.time, up.until), (Some(645), Some(660)));
        assert_eq!(up.text(Edge::Top, d(12, 24)), "10:45 – 11:00");
    }

    #[test]
    fn dropping_on_the_day_grid_moves_by_the_distance_dragged() {
        assert_eq!(hour_at(Some(600), Some(615), 675), 660);
        assert_eq!(hour_at(None, Some(615), 675), 675);
        assert_eq!(hour_at(Some(1410), Some(600), 700), 1425);
    }

    #[test]
    fn a_long_task_counts_on_each_of_its_days_and_a_deadline_does_not() {
        let long = CalLine::new("a", "a", Plan::span(Day::from_ymd_opt(2025, 12, 30).unwrap(), d(1, 2)));
        let past = CalLine { done: true, ..CalLine::new("b", "b", Plan::on(d(1, 2))) };
        let due = CalLine { due: true, ..CalLine::new("c", "c", Plan::on(d(1, 1))) };
        let note = CalLine { icon: "sticky-note".into(), ..CalLine::new("n", "n", Plan::on(d(1, 1))) };
        let tet = CalLine { icon: "flower-2".into(), ..CalLine::new("e", "e", Plan::on(d(1, 1))) };
        let log = year_log(2026, &[long, past, due, note, tet]);
        assert_eq!(log.len(), 365);
        let counts: Vec<_> = log.iter().take(3).map(|x| (x.count, x.did)).collect();
        assert_eq!(counts, [(1, 0), (2, 1), (0, 0)]);
    }

    #[test]
    fn a_note_is_on_the_calendar_only_once_it_has_a_day() {
        let data = Data::default();
        let note = Task { id: "n".into(), form: Form::Note, ..Task::default() };
        assert!(!on_calendar(&data, &note));
        assert!(on_calendar(&data, &Task { plan: Some(Plan::on(d(12, 24))), ..note }));
        assert!(on_calendar(&data, &Task::default()));
    }

    #[test]
    fn a_countdown_stands_on_its_next_day_and_cannot_be_pulled() {
        use blitz_core::{Again, Count};
        let born = Count { again: Again::Year, ahead: Some(1), ..Count::on(Day::from_ymd_opt(1998, 12, 28).unwrap()) };
        let task = |count| Task { id: "e".into(), title: "Sinh nhật mẹ".into(), form: Form::Count, hue: Some(Hue::Pink), time: Some(480), count: Some(count), ..Task::default() };
        let line = event(&task(born), d(12, 24)).unwrap();
        assert_eq!((line.plan, line.hue, line.icon.as_str(), line.time), (Plan::on(d(12, 28)), "pink", "hourglass", None));
        assert_eq!(line.tip, "Sinh nhật mẹ: Còn 4 ngày");
        assert!(!line.movable());
        // Một ngày đã qua mà không trở lại thì chỉ còn đếm lên, không đứng ở ô nào.
        assert_eq!(event(&task(Count::on(d(12, 1))), d(12, 24)), None);
    }
}
