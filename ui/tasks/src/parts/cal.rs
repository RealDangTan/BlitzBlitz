//! Dữ liệu và phần tính chỗ của lịch: việc nào nằm hàng nào, cột nào.
use crate::prelude::*;
use blitz_core::time::{add_days, days_between, days_in_month, weekday};
use chrono::Datelike;

/// Một việc trên lịch: việc có ngày, việc đã xong đặt ở hôm nó xong, hoặc mốc hạn chót.
#[derive(Clone, Debug, PartialEq)]
pub struct CalLine {
    pub id: Id,
    pub title: String,
    pub tip: String,
    pub hue: Word,
    pub pr: Word,
    pub effort: Effort,
    pub plan: Plan,
    pub time: Option<Minute>,
    /// Giờ kết thúc, chỉ có khi người dùng đã kéo cạnh.
    pub until: Option<Minute>,
    pub done: bool,
    /// Việc đã cất, đặt ở hôm nó xong. Việc vừa tick thì chưa phải: nó còn đứng yên tại chỗ một nhịp.
    pub past: bool,
    pub selected: bool,
    pub lifted: bool,
    /// Đang kéo cạnh, hoặc vừa chọn để kéo cạnh trên điện thoại.
    pub pulled: bool,
    /// Mốc hạn chót: chỉ để nhìn và bấm mở, không kéo được.
    pub due: bool,
    /// Dấu đứng trước tên của ghi chú và đếm ngày. Trống thì đây là việc, có ô tick.
    pub icon: String,
    /// Ngày của một dịp: chỉ để nhìn và bấm mở, không dời bằng cách kéo.
    pub fixed: bool,
}

impl CalLine {
    pub fn new(id: impl Into<Id>, title: impl Into<String>, plan: Plan) -> CalLine {
        CalLine {
            id: id.into(),
            title: title.into(),
            tip: String::new(),
            hue: "sky",
            pr: "none",
            effort: Effort::default(),
            plan,
            time: None,
            until: None,
            done: false,
            past: false,
            selected: false,
            lifted: false,
            pulled: false,
            due: false,
            icon: String::new(),
            fixed: false,
        }
    }

    /// Việc và mốc hạn của nó có thể nằm trên cùng một lịch, nên khóa của dòng không chỉ là id.
    pub fn key(&self) -> String {
        if self.due { format!("due:{}", self.id) } else { self.id.clone() }
    }

    pub fn long(&self) -> bool {
        self.plan.end > self.plan.start
    }

    /// Kéo và đổi được. Việc đã xong nằm yên ở ngày nó xong.
    pub fn movable(&self) -> bool {
        !self.due && !self.done && !self.fixed
    }

    /// Nằm trên khung giờ. Việc kéo dài nhiều ngày thì nằm ở hàng "Cả ngày".
    fn timed(&self) -> Option<Minute> {
        self.time.filter(|_| !self.past && !self.due && !self.long())
    }

    fn minutes(&self) -> i64 {
        let from = self.time.unwrap_or_default();
        self.until.filter(|to| *to > from).map_or(self.effort.minutes(), |to| to - from) as i64
    }
}

/// Cạnh đang kéo. Trên lịch tháng là ngày đầu, ngày cuối; trên lịch ngày là giờ bắt đầu, giờ kết thúc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

/// "24/12"
pub(crate) fn dm(d: Day) -> String {
    format!("{}/{}", d.day(), d.month())
}

/// "Thứ năm"
pub(crate) fn weekday_name(d: Day) -> &'static str {
    [t!("Thứ hai"), t!("Thứ ba"), t!("Thứ tư"), t!("Thứ năm"), t!("Thứ sáu"), t!("Thứ bảy"), t!("Chủ nhật")][weekday(d) as usize]
}

/// Một ô ngày trên lịch tháng.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    pub day: Day,
    /// Cách hôm nay bao nhiêu ngày, đúng số trong `data-drop="day:<n>"`.
    pub n: i64,
    /// Thuộc tháng trước hoặc tháng sau.
    pub out: bool,
    /// Số việc không đủ chỗ để hiện.
    pub more: usize,
    pub load: usize,
}

/// Một thanh trên một tuần: từ cột `from` tới cột `to`, ở hàng `row`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bar {
    pub line: CalLine,
    pub from: usize,
    pub to: usize,
    pub row: usize,
    /// Kéo dài từ tuần trước, sang tuần sau.
    pub before: bool,
    pub after: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Week {
    pub days: Vec<Cell>,
    pub bars: Vec<Bar>,
}

/// Các tuần của tháng chứa `month`, mỗi ngày hiện nhiều nhất `rows` việc.
pub(crate) fn weeks(month: Day, today: Day, list: &[CalLine], rows: usize) -> Vec<Week> {
    let first = month.with_day(1).unwrap_or(month);
    let start = add_days(first, -(weekday(first) as i64));
    let total = (weekday(first) as u32 + days_in_month(first.year(), first.month())).div_ceil(7);
    (0..total as i64).map(|w| week(add_days(start, w * 7), first, today, list, rows)).collect()
}

fn week(a: Day, first: Day, today: Day, list: &[CalLine], rows: usize) -> Week {
    let z = add_days(a, 6);
    let mut mine: Vec<&CalLine> = list.iter().filter(|t| t.plan.start <= z && t.plan.end >= a).collect();
    // Việc nhiều ngày nằm trên cùng để thanh của nó liền một hàng; còn lại giữ thứ tự đưa vào.
    mine.sort_by_key(|t| (!t.long(), t.long().then_some(t.plan.start)));
    let (mut busy, mut more, mut bars) = (Vec::<[bool; 7]>::new(), [0; 7], vec![]);
    for t in mine {
        let (from, to) = (days_between(a, t.plan.start.max(a)) as usize, days_between(a, t.plan.end.min(z)) as usize);
        let row = busy.iter().position(|b| !b[from..=to].contains(&true)).unwrap_or(busy.len());
        if row == busy.len() {
            busy.push([false; 7]);
        }
        busy[row][from..=to].fill(true);
        if row < rows {
            bars.push(Bar { line: t.clone(), from, to, row, before: t.plan.start < a, after: t.plan.end > z });
        } else {
            more[from..=to].iter_mut().for_each(|m| *m += 1);
        }
    }
    let cell = |i: usize| {
        let day = add_days(a, i as i64);
        let load = list.iter().filter(|t| t.plan.covers(day)).count();
        Cell { day, n: days_between(today, day), out: (day.year(), day.month()) != (first.year(), first.month()), more: more[i], load }
    };
    Week { days: (0..7).map(cell).collect(), bars }
}

/// Việc có giờ trên lịch ngày. Việc trùng giờ đứng cạnh nhau: mỗi cụm chồng nhau chia đều bề ngang.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    pub line: CalLine,
    pub from: i64,
    pub long: i64,
    pub col: usize,
    pub of: usize,
}

/// `least` là số phút ứng với chiều cao nhỏ nhất của một khối.
pub(crate) fn sides(lines: &[CalLine], day: Day, least: f64) -> Vec<Block> {
    let mut list: Vec<Block> = lines
        .iter()
        .filter(|t| t.plan.start == day)
        .filter_map(|t| Some(Block { from: t.timed()? as i64, long: t.minutes(), line: t.clone(), col: 0, of: 1 }))
        .collect();
    list.sort_by_key(|b| (b.from, -b.long));
    let end = |b: &Block| b.from as f64 + least.max(b.long as f64);
    let (mut head, mut stop) = (0, f64::NEG_INFINITY);
    for i in 0..list.len() {
        if list[i].from as f64 >= stop {
            share(&mut list[head..i]);
            (head, stop) = (i, f64::NEG_INFINITY);
        }
        let taken: Vec<usize> = list[head..i].iter().filter(|x| end(x) > list[i].from as f64).map(|x| x.col).collect();
        list[i].col = (0..).find(|c| !taken.contains(c)).unwrap_or_default();
        stop = stop.max(end(&list[i]));
    }
    share(&mut list[head..]);
    list
}

fn share(group: &mut [Block]) {
    let of = group.iter().map(|b| b.col + 1).max().unwrap_or(1);
    group.iter_mut().for_each(|b| b.of = of);
}

/// Hàng "Cả ngày": việc không có giờ, việc nhiều ngày, mốc hạn, và việc đã xong nằm cuối.
pub(crate) fn whole_day(lines: &[CalLine], day: Day) -> Vec<CalLine> {
    let mut list: Vec<CalLine> = lines.iter().filter(|t| t.plan.covers(day) && t.timed().is_none()).cloned().collect();
    list.sort_by_key(|t| (t.past, !t.due, !t.long()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> Day {
        Day::from_ymd_opt(2026, m, day).unwrap()
    }
    fn line(id: &str, from: Day, to: Day) -> CalLine {
        CalLine::new(id, id, Plan::span(from, to))
    }
    fn at(id: &str, h: Minute, effort: Effort) -> CalLine {
        CalLine { time: Some(h * 60), effort, ..line(id, d(12, 24), d(12, 24)) }
    }

    #[test]
    fn long_tasks_keep_one_row_and_the_rest_is_counted_as_more() {
        let list = [line("one", d(12, 23), d(12, 23)), line("long", d(12, 17), d(12, 25)), line("two", d(12, 23), d(12, 23))];
        let all = weeks(d(12, 5), d(12, 24), &list, 2);
        let w = &all[3];
        assert_eq!(w.days[0].day, d(12, 21));
        let seen: Vec<_> = w.bars.iter().map(|b| (b.line.id.as_str(), b.from, b.to, b.row, b.before, b.after)).collect();
        assert_eq!(seen, [("long", 0, 4, 0, true, false), ("one", 2, 2, 1, false, false)]);
        assert_eq!((w.days[2].more, w.days[2].load, w.days[2].n), (1, 3, -1));
        assert!(all[0].days[0].out && !all[0].days[1].out);
    }

    #[test]
    fn overlapping_tasks_share_the_width_only_inside_their_own_cluster() {
        let list = [at("a", 9, Effort::Hour), at("b", 9, Effort::Quarter), at("c", 13, Effort::HalfDay), at("d", 10, Effort::Hour)];
        let got: Vec<_> = sides(&list, d(12, 24), 24.0).iter().map(|b| (b.line.id.clone(), b.col, b.of)).collect();
        assert_eq!(got, [("a".into(), 0, 2), ("b".into(), 1, 2), ("d".into(), 0, 1), ("c".into(), 0, 1)]);
    }

    #[test]
    fn a_dragged_end_time_wins_over_effort() {
        let long = CalLine { until: Some(11 * 60 + 30), ..at("a", 9, Effort::Quarter) };
        assert_eq!(sides(&[long], d(12, 24), 24.0)[0].long, 150);
    }

    #[test]
    fn done_tasks_and_deadlines_never_sit_on_the_hour_grid() {
        let done = CalLine { done: true, past: true, ..at("a", 9, Effort::Hour) };
        let due = CalLine { due: true, ..at("b", 9, Effort::Hour) };
        let list = [done, line("c", d(12, 20), d(12, 26)), due];
        assert!(sides(&list, d(12, 24), 24.0).is_empty());
        let row: Vec<_> = whole_day(&list, d(12, 24)).iter().map(CalLine::key).collect();
        assert_eq!(row, ["due:b", "c", "a"]);
    }
}
