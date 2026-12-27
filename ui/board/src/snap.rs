//! Hút thẳng hàng: món đang kéo tới gần chỗ thẳng cạnh, thẳng tâm hay cách đều các món khác thì đứng đúng vào đó.
//!
//! Mỗi chiều tính riêng. [`pull`] cho biết phải dời thêm bao nhiêu, [`guides`] cho biết những đường canh cần hiện khi
//! món đã đứng yên ở đó.

use crate::geo::Rect;
use blitz_core::Spot;

/// Những chỗ của khung được đem ra canh khi dời cả món: bốn cạnh, và tâm.
pub const ALL: &str = "nsewc";
/// Hai số lệch nhau ít hơn chừng này thì coi như bằng nhau.
const SAME: f64 = 0.3;

/// Một đường canh trên board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub from: Spot,
    pub to: Spot,
    /// Đo khoảng cách bằng nhau giữa hai món, thay vì đường thẳng hàng.
    pub gap: bool,
}

/// Một khung nhìn theo một chiều: đầu, cuối.
type Span = (f64, f64);

fn span(r: &Rect, across: bool) -> Span {
    if across { (r.x, r.r()) } else { (r.y, r.b()) }
}

fn mid(s: Span) -> f64 {
    (s.0 + s.1) / 2.0
}

/// Những số của khung này được canh, theo các chữ trong `by`. `true` là tâm: tâm chỉ canh với tâm, cạnh chỉ canh với cạnh.
fn marks(s: Span, across: bool, by: &str) -> impl Iterator<Item = (f64, bool)> {
    let (first, last) = if across { ('w', 'e') } else { ('n', 's') };
    [(s.0, false, first), (s.1, false, last), (mid(s), true, 'c')].into_iter().filter(move |(.., key)| by.contains(*key)).map(|(v, center, _)| (v, center))
}

/// Các món đứng cùng hàng với `r`, nhìn theo chiều `across`.
fn row(r: &Rect, others: &[Rect], across: bool) -> Vec<Span> {
    let (a, b) = span(r, !across);
    others.iter().filter(|o| span(o, !across).0 < b && span(o, !across).1 > a).map(|o| span(o, across)).collect()
}

/// Những cách đứng cho khoảng cách đều nhau: dời bao nhiêu, và hai khoảng trống bằng nhau khi đó.
fn even(s: Span, row: &[Span]) -> Vec<(f64, [Span; 2])> {
    let wide = s.1 - s.0;
    let before = |edge: f64| row.iter().copied().filter(|o| o.1 <= edge + SAME).max_by(|a, b| a.1.total_cmp(&b.1));
    let after = |edge: f64| row.iter().copied().filter(|o| o.0 >= edge - SAME).min_by(|a, b| a.0.total_cmp(&b.0));
    let left = row.iter().copied().filter(|o| mid(*o) < mid(s)).max_by(|a, b| a.1.total_cmp(&b.1));
    let right = row.iter().copied().filter(|o| mid(*o) > mid(s)).min_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![];
    // Đứng giữa hai món.
    if let (Some(l), Some(r)) = (left, right) {
        let gap = (r.0 - l.1 - wide) / 2.0;
        if gap > SAME {
            out.push((l.1 + gap - s.0, [(l.1, l.1 + gap), (r.0 - gap, r.0)]));
        }
    }
    // Đứng sau hai món, cách món gần bằng khoảng giữa hai món đó.
    if let Some((l, far)) = left.and_then(|l| before(l.0).map(|far| (l, far))) {
        let gap = l.0 - far.1;
        if gap > SAME {
            out.push((l.1 + gap - s.0, [(far.1, l.0), (l.1, l.1 + gap)]));
        }
    }
    // Đứng trước hai món.
    if let Some((r, far)) = right.and_then(|r| after(r.1).map(|far| (r, far))) {
        let gap = far.0 - r.1;
        if gap > SAME {
            out.push((r.0 - gap - s.1, [(r.0 - gap, r.0), (r.1, far.0)]));
        }
    }
    out
}

fn pull_one(r: &Rect, others: &[Rect], reach: f64, by: &str, across: bool) -> f64 {
    let s = span(r, across);
    let mut best: Option<f64> = None;
    let mut offer = |by: f64| {
        if by.abs() <= reach && best.is_none_or(|b| by.abs() < b.abs()) {
            best = Some(by);
        }
    };
    for (v, center) in marks(s, across, by) {
        for o in others {
            marks(span(o, across), across, ALL).filter(|(_, c)| *c == center).for_each(|(to, _)| offer(to - v));
        }
    }
    // Cách đều chỉ có nghĩa khi dời cả món.
    if by == ALL {
        even(s, &row(r, others, across)).iter().for_each(|(by, _)| offer(*by));
    }
    best.unwrap_or(0.0)
}

/// Phải dời `r` thêm bao nhiêu để nó thẳng hàng với các món `others` ở gần hơn `reach`. `by` là những chỗ được canh:
/// [`ALL`] khi dời cả món, hoặc chỉ những cạnh đang được kéo.
pub fn pull(r: &Rect, others: &[Rect], reach: f64, by: &str) -> (f64, f64) {
    (pull_one(r, others, reach, by, true), pull_one(r, others, reach, by, false))
}

/// Những đường canh của `r` ở đúng chỗ nó đang đứng.
pub fn guides(r: &Rect, others: &[Rect], by: &str) -> Vec<Guide> {
    let mut out: Vec<Guide> = vec![];
    for across in [true, false] {
        // Điểm nằm ở `v` theo chiều đang canh, và ở `along` theo chiều kia.
        let spot = |v: f64, along: f64| if across { Spot { x: v, y: along } } else { Spot { x: along, y: v } };
        for (v, center) in marks(span(r, across), across, by) {
            let same = others.iter().filter(|o| marks(span(o, across), across, ALL).any(|(to, c)| c == center && (to - v).abs() < SAME));
            let ends = same.map(|o| span(o, !across)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
            if let Some((a, b)) = ends {
                let own = span(r, !across);
                out.push(Guide { from: spot(v, a.min(own.0)), to: spot(v, b.max(own.1)), gap: false });
            }
        }
        if by == ALL {
            let level = mid(span(r, !across));
            let found = even(span(r, across), &row(r, others, across)).into_iter().find(|(by, _)| by.abs() < SAME);
            for (a, b) in found.map(|(_, gaps)| gaps).into_iter().flatten() {
                out.push(Guide { from: spot(a, level), to: spot(b, level), gap: true });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn at(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn an_item_lines_up_with_its_neighbour() {
        let other = [at(100.0, 0.0, 150.0, 64.0)];
        // Gần thẳng mép trái thì đứng thẳng, xa quá thì thôi.
        assert_eq!(pull(&at(104.0, 200.0, 90.0, 40.0), &other, 6.0, ALL), (-4.0, 0.0));
        assert_eq!(pull(&at(112.0, 200.0, 90.0, 40.0), &other, 6.0, ALL), (0.0, 0.0));
        // Tâm với tâm.
        assert_eq!(pull(&at(133.0, 200.0, 90.0, 40.0), &other, 6.0, ALL).0, -3.0);
    }

    #[test]
    fn only_the_dragged_side_is_pulled() {
        let other = [at(100.0, 0.0, 150.0, 64.0)];
        // Mép trái cũng gần thẳng, nhưng đang kéo mép phải.
        assert_eq!(pull(&at(103.0, 200.0, 145.0, 40.0), &other, 6.0, "e").0, 2.0);
        assert_eq!(pull(&at(103.0, 200.0, 145.0, 40.0), &other, 6.0, "s"), (0.0, 0.0));
    }

    #[test]
    fn three_in_a_row_keep_the_same_gap() {
        let row = [at(0.0, 0.0, 100.0, 60.0), at(140.0, 3.0, 100.0, 60.0)];
        // Hai món cách nhau 40, nên món thứ ba đứng ở 280.
        let next = at(284.0, 100.0, 70.0, 50.0);
        assert_eq!(pull(&next, &row, 6.0, ALL).0, 0.0);
        let next = Rect { y: 20.0, ..next };
        assert_eq!(pull(&next, &row, 6.0, ALL).0, -4.0);
        let there = guides(&Rect { x: 280.0, ..next }, &row, ALL);
        let gaps: Vec<(f64, f64)> = there.iter().filter(|g| g.gap).map(|g| (g.from.x, g.to.x)).collect();
        assert_eq!(gaps, [(100.0, 140.0), (240.0, 280.0)]);
        // Đứng giữa hai món cũng vậy.
        let pair = [at(0.0, 0.0, 100.0, 60.0), at(300.0, 0.0, 100.0, 60.0)];
        assert_eq!(pull(&at(163.0, 11.0, 80.0, 30.0), &pair, 6.0, ALL).0, -3.0);
    }

    #[test]
    fn a_guide_runs_through_everything_it_lines_up() {
        let others = [at(100.0, 0.0, 150.0, 64.0), at(100.0, 500.0, 60.0, 20.0), at(400.0, 0.0, 9.0, 9.0)];
        let lines = guides(&at(100.0, 200.0, 91.0, 41.0), &others, ALL);
        assert_eq!(lines, [Guide { from: Spot { x: 100.0, y: 0.0 }, to: Spot { x: 100.0, y: 520.0 }, gap: false }]);
        assert!(guides(&at(700.0, 200.0, 91.0, 41.0), &others, ALL).is_empty());
    }
}
