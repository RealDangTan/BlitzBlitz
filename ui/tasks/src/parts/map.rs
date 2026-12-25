//! Hình học của priority matrix: chỗ đứng của từng chấm, gộp chấm chồng nhau, tách nhóm. Không đụng tới màn hình nên thử được bằng test.
use crate::prelude::*;
use std::collections::{HashMap, HashSet};

/// Một việc trên bản đồ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapDot {
    pub id: Id,
    pub title: String,
    /// Chỗ người dùng đã đặt. Không khớp với Priority và Effort nữa thì bỏ qua.
    pub spot: Option<Spot>,
    pub priority: Priority,
    pub effort: Effort,
    /// Nhóm màu: một Section, hoặc một thư mục.
    pub group: String,
    pub hue: Word,
    pub done: bool,
    pub selected: bool,
    pub lifted: bool,
    pub date: String,
    pub place: String,
    pub tags: Vec<Tag>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapGroup {
    pub id: String,
    pub title: String,
    pub hue: Word,
}

pub(crate) const DOT: f64 = 24.0;
pub(crate) const PACK: f64 = 54.0;

/// Số nguyên gần nhất; đúng giữa thì lên, giống trình duyệt.
pub(crate) fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// Một điểm trên màn hình, tính bằng px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Px {
    pub x: f64,
    pub y: f64,
}

/// Vùng đặt chấm, trừ lề cho tên trục.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
    pub l: f64,
    pub t: f64,
    pub w: f64,
    pub h: f64,
}

impl Area {
    pub fn of(w: f64, h: f64) -> Area {
        Area { l: 16.0, t: 34.0, w: (w - 32.0).max(80.0), h: (h - 52.0).max(80.0) }
    }

    pub fn px(&self, s: Spot) -> Px {
        Px { x: round(self.l + s.x * self.w), y: round(self.t + s.y * self.h) }
    }

    pub fn spot(&self, x: f64, y: f64) -> Spot {
        let fit = |v: f64| v.clamp(0.0, 0.9999);
        Spot { x: fit((x - self.l) / self.w), y: fit((y - self.t) / self.h) }
    }
}

/// Việc chưa ai đặt chỗ thì giữ một ghế riêng trong ô của nó, để không nhảy lung tung mỗi lần danh sách đổi.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Seats {
    scope: String,
    at: HashMap<Id, ((Priority, Effort), usize)>,
    /// Thứ tự vẽ. Việc cũ giữ nguyên hàng để chấm lướt đi thay vì vẽ lại.
    pub row: Vec<Id>,
}

impl Seats {
    pub fn next(&self, dots: &[MapDot], scope: &str) -> Seats {
        let old = if self.scope == scope { self.at.clone() } else { HashMap::new() };
        let mut used: HashMap<(Priority, Effort), HashSet<usize>> = HashMap::new();
        let mut at = HashMap::new();
        let (kept, late): (Vec<_>, Vec<_>) = dots.iter().partition(|t| old.get(&t.id).is_some_and(|s| s.0 == (t.priority, t.effort)));
        for t in kept {
            used.entry(old[&t.id].0).or_default().insert(old[&t.id].1);
            at.insert(t.id.clone(), old[&t.id]);
        }
        for t in late {
            let cell = (t.priority, t.effort);
            let taken = used.entry(cell).or_default();
            let k = (0..).find(|k| !taken.contains(k)).unwrap_or_default();
            taken.insert(k);
            at.insert(t.id.clone(), (cell, k));
        }
        let mut row: Vec<Id> = self.row.iter().filter(|id| at.contains_key(*id)).cloned().collect();
        row.extend(dots.iter().filter(|t| !self.row.contains(&t.id)).map(|t| t.id.clone()));
        Seats { scope: scope.to_owned(), at, row }
    }

    pub fn home(&self, t: &MapDot) -> Spot {
        if let Some(s) = t.spot.filter(|s| mark(*s) == (t.priority, t.effort)) {
            return s;
        }
        let k = self.at.get(&t.id).map_or(0, |s| s.1) as f64 + 1.0;
        let (r, ef) = (3.0 - t.priority as usize as f64, t.effort as usize as f64);
        Spot {
            x: (ef + 0.12 + 0.76 * (0.31 + r * 0.17 + k * 0.7549).fract()) / 4.0,
            y: (r + 0.16 + 0.68 * (0.13 + ef * 0.23 + k * 0.5698).fract()) / 4.0,
        }
    }
}

/// Vài chấm che nhau gần hết, vẽ thành một vòng có số.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pack {
    pub x: f64,
    pub y: f64,
    pub ids: Vec<Id>,
}

/// Cặp gần nhất gộp trước, tới khi không còn cặp nào che nhau.
pub(crate) fn packs(dots: &[(Id, Px)]) -> Vec<Pack> {
    let mut all: Vec<Pack> = dots.iter().map(|(id, p)| Pack { x: p.x, y: p.y, ids: vec![id.clone()] }).collect();
    let size = |p: &Pack| if p.ids.len() > 1 { PACK } else { DOT };
    loop {
        let mut best = None;
        let mut least = 1.0;
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate().skip(i + 1) {
                let far = if a.ids.len() < 2 && b.ids.len() < 2 { DOT * 0.62 } else { (size(a) + size(b)) * 0.4 };
                let d = (a.x - b.x).hypot(a.y - b.y) / far;
                if d < least {
                    (least, best) = (d, Some((i, j)));
                }
            }
        }
        let Some((i, j)) = best else { break };
        let b = all.remove(j);
        let a = &mut all[i];
        let (n, m) = (a.ids.len() as f64, b.ids.len() as f64);
        (a.x, a.y) = ((a.x * n + b.x * m) / (n + m), (a.y * n + b.y * m) / (n + m));
        a.ids.extend(b.ids);
    }
    all.into_iter().filter(|p| p.ids.len() > 1).map(|p| Pack { x: round(p.x), y: round(p.y), ..p }).collect()
}

/// Nhóm đã tách: các chấm xếp tổ ong trong một vòng tròn trắng nằm gọn trong bản đồ.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fan {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub at: Vec<(Id, Px)>,
}

impl Fan {
    pub fn of(p: &Pack, w: f64, h: f64) -> Fan {
        const GAP: f64 = 38.0;
        let n = (p.ids.len() as f64).sqrt().ceil() as i32 + 1;
        let mut all = vec![];
        for k in -n..=n {
            for i in -n..=n {
                let (x, y) = ((i as f64 + if k % 2 != 0 { 0.5 } else { 0.0 }) * GAP, k as f64 * GAP * 0.866);
                all.push((round(x.hypot(y)), Px { x, y }));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.y.total_cmp(&b.1.y)).then(a.1.x.total_cmp(&b.1.x)));
        let seats: Vec<Px> = all.into_iter().take(p.ids.len()).map(|a| a.1).collect();
        let many = seats.len().max(1) as f64;
        let (mx, my) = (seats.iter().map(|q| q.x).sum::<f64>() / many, seats.iter().map(|q| q.y).sum::<f64>() / many);
        let r = round(seats.iter().map(|q| (q.x - mx).hypot(q.y - my)).fold(0.0, f64::max) + 28.0);
        let (x, y) = (p.x.min(w - r).max(r), p.y.min(h - r).max(r));
        let at = p.ids.iter().zip(&seats).map(|(id, q)| (id.clone(), Px { x: round(x + q.x - mx), y: round(y + q.y - my) })).collect();
        Fan { x, y, r, at }
    }
}

/// Chấm gần nhất theo một hướng, để đi bằng phím mũi tên.
pub(crate) fn toward(from: Px, dir: (f64, f64), dots: &[(Id, Px)]) -> Option<&Id> {
    let far = |q: &Px| {
        let (x, y) = (q.x - from.x, q.y - from.y);
        let go = x * dir.0 + y * dir.1;
        (go >= 4.0).then(|| go + ((x * dir.1).abs() + (y * dir.0).abs()) * 2.2)
    };
    dots.iter().filter_map(|(id, q)| far(q).map(|f| (id, f))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(id: &str, priority: Priority, effort: Effort, spot: Option<Spot>) -> MapDot {
        MapDot { id: id.into(), priority, effort, spot, ..Default::default() }
    }

    #[test]
    fn a_dot_stays_where_the_user_put_it() {
        let spot = Spot { x: 0.3, y: 0.1 };
        let (p, e) = mark(spot);
        let t = dot("a", p, e, Some(spot));
        let seats = Seats::default().next(std::slice::from_ref(&t), "");
        assert_eq!(seats.home(&t), spot);
    }

    #[test]
    fn a_spot_that_no_longer_matches_is_replaced_by_a_seat_in_the_right_cell() {
        let t = dot("a", Priority::Low, Effort::ALL[3], Some(Spot { x: 0.1, y: 0.1 }));
        let seats = Seats::default().next(std::slice::from_ref(&t), "");
        assert_eq!(mark(seats.home(&t)), (Priority::Low, Effort::ALL[3]));
    }

    #[test]
    fn unplaced_dots_keep_their_seat_when_others_come_and_go() {
        let list: Vec<MapDot> = ["a", "b", "c"].map(|id| dot(id, Priority::None, Effort::ALL[0], None)).into();
        let one = Seats::default().next(&list, "x");
        let two = one.next(&list[1..], "x");
        assert_eq!(one.home(&list[1]), two.home(&list[1]));
        assert_eq!(one.home(&list[2]), two.home(&list[2]));
        assert_eq!(two.row, ["b", "c"]);
        assert_ne!(one.home(&list[0]), one.home(&list[1]));
    }

    #[test]
    fn only_dots_that_hide_each_other_are_packed() {
        let p = |id: &str, x: f64| (id.to_owned(), Px { x, y: 50.0 });
        let packed = packs(&[p("a", 10.0), p("b", 18.0), p("c", 200.0)]);
        assert_eq!(packed.len(), 1);
        assert_eq!(packed[0].ids, ["a", "b"]);
        assert_eq!(packed[0].x, 14.0);
        assert!(packs(&[p("a", 10.0), p("b", 26.0)]).is_empty());
    }

    #[test]
    fn an_opened_pack_fits_inside_the_map_and_separates_every_dot() {
        let pack = Pack { x: 5.0, y: 5.0, ids: (0..9).map(|i| i.to_string()).collect() };
        let fan = Fan::of(&pack, 868.0, 620.0);
        assert!(fan.x >= fan.r && fan.y >= fan.r);
        for (i, (_, a)) in fan.at.iter().enumerate() {
            assert!((a.x - fan.x).hypot(a.y - fan.y) <= fan.r);
            assert!(fan.at.iter().skip(i + 1).all(|(_, b)| (a.x - b.x).hypot(a.y - b.y) >= DOT));
        }
    }

    #[test]
    fn arrow_keys_go_to_the_nearest_dot_in_that_direction() {
        let list = [("a".to_owned(), Px { x: 0.0, y: 0.0 }), ("b".to_owned(), Px { x: 50.0, y: 5.0 }), ("c".to_owned(), Px { x: 5.0, y: 90.0 })];
        assert_eq!(toward(list[0].1, (1.0, 0.0), &list).unwrap(), "b");
        assert_eq!(toward(list[0].1, (0.0, 1.0), &list).unwrap(), "c");
        assert_eq!(toward(list[0].1, (-1.0, 0.0), &list), None);
    }
}
