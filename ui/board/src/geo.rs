//! Phép tính trên mặt vẽ: vị trí, chỗ trống, phóng to, nét bút. Chỉ có số vào và số ra, không đụng tới màn hình.

use crate::thing::{Thing, What};
use blitz_core::{Id, Spot};
pub use kit::geo::{Camera, Rect, bound, near, num, wheel_zoom};

// ---- Sắp xếp

/// Khung nào đang chứa tâm của từng món. Mũi tên thì tính theo những đầu thả tự do. Trả về những món đổi khung.
pub fn rehome<'a>(all: &[&'a Thing], moved: impl Fn(&Thing) -> bool) -> Vec<(&'a Thing, Option<Id>)> {
    let frames: Vec<&&Thing> = all.iter().filter(|t| t.what() == What::Frame).collect();
    let mut out = vec![];
    for t in all.iter().filter(|t| t.what() != What::Frame && moved(t)) {
        let r = if t.is_link() { bound(t.loose_ends().map(Rect::point)) } else { Some(t.rect()) };
        let inside = |f: &Thing, r: Rect| {
            let o = f.rect();
            r.cx() > o.x && r.cx() < o.r() && r.cy() > o.y && r.cy() < o.b()
        };
        let home = r.and_then(|r| frames.iter().rev().find(|f| inside(f, r))).map(|f| f.id.clone());
        if home != t.frame {
            out.push((*t, home));
        }
    }
    out
}

/// Xếp các món thành lưới ngay ngắn, theo thứ tự đang đọc. Trả về góc trên trái mới của từng món.
pub fn tidy(items: &[(Id, Rect)]) -> Vec<(Id, Spot)> {
    let Some(all) = bound(items.iter().map(|(_, r)| *r)) else { return vec![] };
    // Món cách nhau quá 70 theo chiều dọc là khác hàng. So từng cặp thì thứ tự không nhất quán, nên gom hàng trước.
    let mut by_top: Vec<&(Id, Rect)> = items.iter().collect();
    by_top.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    let mut rows: Vec<Vec<&(Id, Rect)>> = vec![];
    for it in by_top {
        match rows.last_mut() {
            Some(row) if it.1.y - row[0].1.y <= 70.0 => row.push(it),
            _ => rows.push(vec![it]),
        }
    }
    rows.iter_mut().for_each(|row| row.sort_by(|a, b| a.1.x.total_cmp(&b.1.x)));
    let order: Vec<&(Id, Rect)> = rows.concat();
    let across = (order.len() as f64).sqrt().ceil() as usize;
    let step = order.iter().map(|(_, r)| r.w).fold(0.0, f64::max) + 18.0;
    let mut y = all.y;
    let mut out = vec![];
    for row in order.chunks(across) {
        out.extend(row.iter().enumerate().map(|(i, (id, _))| (id.clone(), Spot { x: all.x + i as f64 * step, y })));
        y += row.iter().map(|(_, r)| r.h).fold(0.0, f64::max) + 18.0;
    }
    out
}

/// Phần mặt vẽ đang nhìn thấy, để tìm chỗ trống cho món mới.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub view: Camera,
    pub w: f64,
    /// Bề cao không bị khay hay bảng che.
    pub h: f64,
}

/// Tìm chỗ trống gần giữa màn hình nhất cho từng món, theo cỡ của nó.
pub fn open_spots(sizes: &[(f64, f64)], on: Window, taken: impl IntoIterator<Item = Rect>) -> Vec<Spot> {
    const GAP: f64 = 14.0;
    let (z, pan) = (on.view.zoom / 100.0, on.view.pan);
    let tall = on.h / z;
    let (x0, y0) = (-pan.x / z + GAP, -pan.y / z + GAP);
    let mut full: Vec<Rect> = taken.into_iter().collect();
    let mut out = vec![];
    for &(w, h) in sizes {
        let x1 = (on.w - pan.x) / z - GAP - w;
        let (mx, my) = ((on.w / 2.0 - pan.x) / z - w / 2.0, y0 + tall / 2.0 - h / 2.0);
        let mut best: Option<(f64, f64, f64)> = None;
        let mut y = y0;
        while y <= y0 + tall * 2.0 - h {
            let mut x = x0;
            while x <= x1 {
                let far = (x - mx).hypot(y - my);
                let here = Rect { x: x - GAP, y: y - GAP, w: w + 2.0 * GAP, h: h + 2.0 * GAP };
                if best.is_none_or(|(.., d)| far < d) && !full.iter().any(|r| here.touches(r)) {
                    best = Some((x, y, far));
                }
                x += 16.0;
            }
            y += 16.0;
        }
        let shift = out.len() as f64 * 24.0;
        let (x, y) = best.map_or((mx + shift, my + shift), |(x, y, _)| (x, y));
        full.push(Rect { x, y, w, h });
        out.push(Spot { x: near(x), y: near(y) });
    }
    out
}

// ---- Xoay

/// `p` nằm ở đâu sau khi xoay quanh `about` một góc `deg` độ, theo chiều kim đồng hồ.
pub fn spin(p: Spot, about: Spot, deg: f64) -> Spot {
    if deg == 0.0 {
        return p;
    }
    let ((sin, cos), (x, y)) = (deg.to_radians().sin_cos(), (p.x - about.x, p.y - about.y));
    Spot { x: about.x + x * cos - y * sin, y: about.y + x * sin + y * cos }
}

/// Khung thẳng nhỏ nhất bao quanh `r` đã xoay quanh tâm của nó.
pub fn spun(r: &Rect, deg: f64) -> Rect {
    if deg == 0.0 {
        return *r;
    }
    let (sin, cos) = deg.to_radians().sin_cos();
    let (w, h) = ((r.w * cos).abs() + (r.h * sin).abs(), (r.w * sin).abs() + (r.h * cos).abs());
    Rect { x: r.cx() - w / 2.0, y: r.cy() - h / 2.0, w, h }
}

/// Đưa góc về khoảng từ -180 tới 180, không lấy số lẻ.
pub fn tidy_turn(deg: f64) -> f64 {
    let deg = near(deg).rem_euclid(360.0);
    if deg > 180.0 { deg - 360.0 } else { deg }
}

// ---- Phóng to cho vừa

/// Máy tính, vừa mở board: cỡ lớn nhất, tới 100%, mà cả board vẫn lọt vào màn hình khi mép trái đứng yên. Món trên cùng
/// nằm thấp thì kéo mặt vẽ lên, để phía trên không trống một khoảng.
pub fn home(items: impl IntoIterator<Item = Rect>, w: f64, h: f64) -> Camera {
    const HEAD: f64 = 48.0;
    let Some(all) = bound(items) else { return Camera::default() };
    let up = (HEAD - all.y).min(0.0);
    let zoom = (100.0 * (w / (all.r() + 22.0)).min((h - 114.0) / (all.b() + up + 8.0))).floor().clamp(20.0, 100.0);
    Camera { zoom, pan: Spot { x: 0.0, y: near(up * zoom / 100.0) } }
}

/// Máy tính: mọi món nằm giữa phần còn nhìn thấy, không phóng quá 100%.
pub fn whole(items: impl IntoIterator<Item = Rect>, w: f64, room: f64) -> Camera {
    const EDGE: f64 = 26.0;
    let Some(all) = bound(items) else { return Camera::default() };
    let zoom = (100.0 * ((w - 2.0 * EDGE) / all.w).min((room - 2.0 * EDGE) / all.h)).floor().clamp(20.0, 100.0);
    let z = zoom / 100.0;
    Camera { zoom, pan: Spot { x: near(w / 2.0 - all.cx() * z), y: near(room / 2.0 - all.cy() * z) } }
}

/// Điện thoại: đặt mặt vẽ sao cho thấy trọn các món. `edge` là khoảng chừa ở mép, `room` là bề cao còn nhìn thấy.
pub fn seat(items: impl IntoIterator<Item = Rect>, edge: f64, w: f64, room: f64) -> Camera {
    let Some(all) = bound(items) else { return Camera::default() };
    let (wide, tall) = (all.w, all.h + 6.0);
    let free = room - 2.0 * edge;
    let zoom = (100.0 * ((w - 2.0 * edge) / wide).min(free / tall)).floor().clamp(20.0, 100.0);
    let z = zoom / 100.0;
    let left = (w - wide * z) / 2.0;
    let top = edge + if zoom < 100.0 { (free - tall * z).max(0.0) / 2.0 } else { 0.0 };
    Camera { zoom, pan: Spot { x: near(left - all.x * z), y: near(top - all.y * z) } }
}

// ---- Nét bút

/// Đường nét mượt qua các điểm vừa vẽ, tính từ góc trên trái của nét, và khung của nó. Nét ngang có bề cao bằng 0, nét dọc
/// có bề ngang bằng 0, một cái chấm thì cả hai. `None` khi chưa có điểm nào.
pub fn stroke(points: &[Spot]) -> Option<(String, Rect)> {
    let r = bound(points.iter().map(|p| Rect::point(*p)))?;
    let shifted: Vec<Spot> = points.iter().map(|p| Spot { x: p.x - r.x, y: p.y - r.y }).collect();
    Some((stroke_path(&shifted), r))
}

/// Đường đi mượt qua các điểm và dừng đúng ở điểm cuối. Chỉ có một điểm thì là một đoạn ngắn tới mức chỉ thấy đầu tròn của
/// nét, tức là một cái chấm; đoạn dài đúng 0 thì không phải nơi nào cũng vẽ ra và bấm trúng được.
pub fn stroke_path(points: &[Spot]) -> String {
    let mut d = String::new();
    for (i, q) in points.iter().enumerate() {
        match i.checked_sub(1).map(|i| points[i]) {
            None => d = format!("M{} {}", num(q.x), num(q.y)),
            Some(p) => d += &format!("Q{} {} {} {}", num(p.x), num(p.y), num((p.x + q.x) / 2.0), num((p.y + q.y) / 2.0)),
        }
    }
    if let Some(q) = points.last() {
        let more = if points.len() == 1 { 0.01 } else { 0.0 };
        d += &format!("L{} {}", num(q.x + more), num(q.y));
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Hue;
    use blitz_core::model::{BoardItem, ItemKind};

    const fn at(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn turning_keeps_the_middle_in_place() {
        let (r, mid) = (at(0.0, 0.0, 100.0, 40.0), Spot { x: 50.0, y: 20.0 });
        let p = spin(Spot { x: 100.0, y: 20.0 }, mid, 90.0);
        assert!((p.x - 50.0).abs() < 1e-9 && (p.y - 70.0).abs() < 1e-9);
        let s = spun(&r, 90.0);
        assert!((s.x - 30.0).abs() < 1e-9 && (s.y + 30.0).abs() < 1e-9 && (s.w - 40.0).abs() < 1e-9);
        assert_eq!(spun(&r, 0.0), r);
        assert_eq!([0.4, 359.0, -181.0, 540.0].map(tidy_turn), [0.0, -1.0, 179.0, 180.0]);
    }

    fn thing(id: &str, kind: ItemKind, r: Rect) -> Thing {
        Thing { item: BoardItem { id: id.into(), kind, x: r.x, y: r.y, w: r.w, h: r.h, hue: Some(Hue::Mint), ..BoardItem::default() }, task: None }
    }

    #[test]
    fn an_item_belongs_to_the_top_frame_under_its_centre() {
        let low = thing("low", ItemKind::Frame, at(0.0, 0.0, 400.0, 400.0));
        let top = thing("top", ItemKind::Frame, at(0.0, 0.0, 200.0, 200.0));
        let n = thing("n", ItemKind::Note, at(20.0, 20.0, 100.0, 100.0));
        let away = thing("away", ItemKind::Note, at(900.0, 20.0, 100.0, 100.0));
        let moves = rehome(&[&low, &top, &n, &away], |_| true);
        assert_eq!(moves.iter().map(|(t, f)| (t.id.as_str(), f.as_deref())).collect::<Vec<_>>(), [("n", Some("top"))]);
    }

    #[test]
    fn an_arrow_goes_with_the_frame_its_loose_ends_stand_in() {
        let frame = thing("f", ItemKind::Frame, at(0.0, 0.0, 400.0, 400.0));
        let arrow = |to: Option<&str>, b: Option<Spot>| {
            let mut t = thing("l", ItemKind::Arrow, at(0.0, 0.0, 0.0, 0.0));
            (t.item.a, t.item.to, t.item.b) = (Some(Spot { x: 100.0, y: 100.0 }), to.map(Id::from), b);
            t
        };
        let home = |l: &Thing| rehome(&[&frame, l], |_| true).first().and_then(|m| m.1.clone());
        assert_eq!(home(&arrow(Some("x"), None)).as_deref(), Some("f"));
        assert_eq!(home(&arrow(None, Some(Spot { x: 900.0, y: 100.0 }))), None);
    }

    #[test]
    fn tidying_keeps_the_reading_order_and_nothing_overlaps() {
        let items: Vec<(Id, Rect)> =
            [("c", 10.0, 300.0), ("b", 260.0, 40.0), ("a", 0.0, 0.0), ("d", 200.0, 290.0)].map(|(id, x, y)| (id.into(), at(x, y, 146.0, 140.0))).into();
        let placed = tidy(&items);
        assert_eq!(placed.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d"]);
        assert_eq!(placed[3].1, Spot { x: 164.0, y: 158.0 });
        assert!(tidy(&[]).is_empty());
    }

    #[test]
    fn new_items_land_where_nothing_is() {
        let on = Window { view: Camera::default(), w: 1000.0, h: 700.0 };
        let taken = [at(300.0, 200.0, 400.0, 300.0)];
        let sizes = [(220.0, 156.0), (165.0, 220.0), (220.0, 124.0)];
        let spots = open_spots(&sizes, on, taken);
        let rects: Vec<Rect> = spots.iter().zip(sizes).map(|(p, (w, h))| at(p.x, p.y, w, h)).collect();
        assert!(rects.iter().all(|r| !r.touches(&taken[0])));
        assert!(!rects[0].touches(&rects[1]) && !rects[1].touches(&rects[2]) && !rects[0].touches(&rects[2]));
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer_still() {
        let v = Camera { zoom: 80.0, pan: Spot { x: 30.0, y: -20.0 } };
        let p = Spot { x: 400.0, y: 300.0 };
        assert_eq!(v.at(p), v.zoomed(160.0, p).at(p));
    }

    #[test]
    fn a_whole_board_fits_the_phone() {
        let items = [at(48.0, 136.0, 1000.0, 600.0)];
        let v = seat(items, 14.0, 412.0, 574.0);
        let seen = items[0].seen(&v);
        assert!(seen.x >= 0.0 && seen.r() <= 412.0 && seen.y >= 0.0 && seen.b() <= 574.0, "{seen:?}");
        assert_eq!(seat([], 26.0, 412.0, 574.0), Camera::default());
    }

    #[test]
    fn a_board_opens_with_its_top_item_near_the_top() {
        let look = |y: f64| home([at(48.0, y, 1000.0, 600.0)], 1092.0, 838.0);
        assert_eq!(look(136.0), Camera { zoom: 100.0, pan: Spot { x: 0.0, y: -88.0 } });
        // Đã sát mép trên thì đứng yên.
        assert_eq!(look(20.0), Camera::default());
        assert_eq!(home([], 1092.0, 838.0), Camera::default());
    }

    #[test]
    fn everything_comes_back_into_view() {
        let look = |items: [Rect; 2]| {
            let v = whole(items, 1092.0, 724.0);
            let seen = |r: Rect| {
                let r = r.seen(&v);
                r.x >= 0.0 && r.r() <= 1092.0 && r.y >= 0.0 && r.b() <= 724.0
            };
            (v.zoom, items.into_iter().all(seen))
        };
        let main = at(48.0, 136.0, 1000.0, 600.0);
        assert_eq!(look([main, at(300.0, 200.0, 100.0, 80.0)]), (100.0, true));
        assert_eq!(look([main, at(-2400.0, -900.0, 300.0, 200.0)]), (30.0, true));
        // Ít món thì không phóng quá cỡ thật.
        assert_eq!(look([at(9000.0, 3000.0, 100.0, 80.0), at(9200.0, 3000.0, 100.0, 80.0)]), (100.0, true));
        assert_eq!(whole([], 1092.0, 724.0), Camera::default());
    }

    #[test]
    fn a_stroke_ends_where_the_pen_left() {
        let p = |x: f64, y: f64| Spot { x, y };
        let (d, r) = stroke(&[p(10.0, 10.0), p(20.0, 10.0), p(20.0, 30.0)]).unwrap();
        assert_eq!(d, "M0 0Q0 0 5 0Q10 0 10 10L10 20");
        assert_eq!(r, at(10.0, 10.0, 10.0, 20.0));
        assert!(stroke(&[]).is_none());
    }

    #[test]
    fn a_tap_with_the_pen_is_a_dot_and_a_flat_line_is_kept() {
        let p = |x: f64, y: f64| Spot { x, y };
        assert_eq!(stroke(&[p(5.0, 7.0)]), Some(("M0 0L0.01 0".to_owned(), at(5.0, 7.0, 0.0, 0.0))));
        assert_eq!(stroke(&[p(10.0, 10.0), p(30.0, 10.0)]), Some(("M0 0Q0 0 10 0L20 0".to_owned(), at(10.0, 10.0, 20.0, 0.0))));
        assert_eq!(stroke(&[p(4.0, 9.0), p(4.0, 1.0)]).unwrap().1, at(4.0, 1.0, 0.0, 8.0));
    }
}
