//! Mũi tên: mỗi đầu bám vào đâu, và đường đi giữa hai đầu. Chỉ có số vào và số ra, không đụng tới màn hình.
//!
//! Viền hình và đường cong do `kurbo` tính, đường gấp khúc vòng tránh hình do `connector-routing` tìm.
//!
//! | Một đầu | Bản ghi, với `from` và `a`. Đầu kia là `to` và `b` |
//! |---|---|
//! | Thả tự do | không có `from`, `a` là điểm trên board |
//! | Bám một món, tự chọn phía quay về đầu kia | chỉ có `from` |
//! | Bám đúng một chỗ trên viền món | có cả hai, `a` đi từ 0 tới 1 theo bề ngang và bề cao của món khi chưa xoay |
//! | Bám vào một mũi tên khác | có cả hai, `a.x` đi từ 0 ở đuôi tới 1 ở mũi của mũi tên đó |

use crate::geo::{Rect, spin};
use crate::style::Cap;
use crate::thing::{Thing, What};
use blitz_core::model::BoardItem;
use blitz_core::{Id, Spot, shape};
use connector_routing as cr;
use kurbo::{Affine, BezPath, Ellipse, Line, ParamCurve, ParamCurveArclen, ParamCurveDeriv, ParamCurveNearest, PathEl, PathSeg, Point, RoundedRect, Shape, Vec2};
use std::ops::Deref;

/// Sai số khi đo độ dài đường cong.
const FINE: f64 = 0.01;
/// Mũi tên bám mũi tên nhiều nhất chừng này tầng. Hai máy sửa cùng lúc có thể nối chúng thành vòng.
const DEEP: u8 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

impl Side {
    const ALL: [Side; 4] = [Side::Left, Side::Top, Side::Right, Side::Bottom];

    fn out(self) -> Vec2 {
        match self {
            Side::Left => Vec2::new(-1.0, 0.0),
            Side::Top => Vec2::new(0.0, -1.0),
            Side::Right => Vec2::new(1.0, 0.0),
            Side::Bottom => Vec2::new(0.0, 1.0),
        }
    }

    fn back(self) -> Side {
        Side::toward(-self.out())
    }

    fn flat(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }

    /// Phía mà `v` chỉ về nhiều nhất.
    fn toward(v: Vec2) -> Side {
        match v.x.abs() >= v.y.abs() {
            true if v.x > 0.0 => Side::Right,
            true => Side::Left,
            false if v.y > 0.0 => Side::Bottom,
            false => Side::Top,
        }
    }

    /// Thư viện tìm đường tính trục dọc đi lên, còn màn hình đi xuống.
    fn dir(self) -> cr::DirSet {
        match self {
            Side::Left => cr::DirSet::LEFT,
            Side::Top => cr::DirSet::DOWN,
            Side::Right => cr::DirSet::RIGHT,
            Side::Bottom => cr::DirSet::UP,
        }
    }
}

fn point(p: Spot) -> Point {
    Point::new(p.x, p.y)
}

fn spot(p: Point) -> Spot {
    Spot { x: p.x, y: p.y }
}

/// Bớt số lẻ, để đường ghi ra gọn.
fn trim(p: Point) -> Point {
    Point::new((p.x * 100.0).round() / 100.0, (p.y * 100.0).round() / 100.0)
}

// ---- Viền của một món

/// Viền đúng như đang vẽ, tính cả góc xoay: ô tròn là hình tròn, hình thoi là hình thoi, nét bút là chính nét đó.
fn edge_of(t: &Thing) -> BezPath {
    let (r, deg) = (t.rect(), t.turn());
    let path = flat_edge(t);
    if deg == 0.0 { path } else { Affine::rotate_about(deg.to_radians(), (r.cx(), r.cy())) * path }
}

fn flat_edge(t: &Thing) -> BezPath {
    let r = t.rect();
    let all = kurbo::Rect::new(r.x, r.y, r.r(), r.b());
    let round = |by: f64| RoundedRect::from_rect(all, by).to_path(FINE);
    match t.what() {
        What::Path => Affine::translate((r.x, r.y)) * BezPath::from_svg(&t.path).unwrap_or_default(),
        What::Dot => Ellipse::from_rect(all).to_path(FINE),
        What::Box => Affine::translate((r.x, r.y)) * BezPath::from_svg(&shape::outline(t.shape(), r.w, r.h, t.raw).edge).unwrap_or_default(),
        What::Stamp => round(0.3 * r.w),
        What::Text => all.to_path(FINE),
        What::Note => round(6.0),
        What::Pic => round(14.0),
        What::Frame => round(22.0),
        What::Card | What::Link => round(18.0),
    }
}

/// Hướng `v` sau khi món xoay `deg` độ.
fn turned(v: Vec2, deg: f64) -> Vec2 {
    point(spin(spot(v.to_point()), Spot { x: 0.0, y: 0.0 }, deg)).to_vec2()
}

/// Đi từ `from` theo hướng `u` thì ra khỏi viền ở đâu.
fn leave(edge: &BezPath, from: Point, u: Vec2) -> Option<Point> {
    let ray = Line::new(from, from + u * 1e4);
    let hits = edge.segments().flat_map(|s| s.intersect_line(ray));
    hits.map(|h| h.line_t).filter(|t| (0.0..=1.0).contains(t)).max_by(f64::total_cmp).map(|t| ray.eval(t))
}

/// Giữa bốn cạnh, là những chỗ mũi tên thích bám nhất. Nét bút không có cạnh nào.
fn middles(t: &Thing, edge: &BezPath) -> Vec<Point> {
    let (r, open) = (t.rect(), t.what() == What::Path);
    Side::ALL.into_iter().filter(|_| !open).filter_map(|s| leave(edge, Point::new(r.cx(), r.cy()), turned(s.out(), t.turn()))).collect()
}

/// Điểm trên đường gần `p` nhất.
struct Near {
    p: Point,
    far: f64,
    /// Nằm ở đoạn thứ mấy, và ở đâu trên đoạn đó.
    seg: usize,
    t: f64,
}

fn nearest(path: &BezPath, p: Point) -> Option<Near> {
    let each = path.segments().enumerate().map(|(seg, s)| (seg, s, s.nearest(p, FINE)));
    each.min_by(|a, b| a.2.distance_sq.total_cmp(&b.2.distance_sq)).map(|(seg, s, n)| Near { p: s.eval(n.t), far: n.distance_sq.sqrt(), seg, t: n.t })
}

// ---- Chỗ trên một mũi tên

/// Điểm cách đuôi `k` phần đường đi, và hướng đi của đường ở đó.
fn along(path: &BezPath, k: f64) -> Option<(Point, Vec2)> {
    let segs: Vec<(PathSeg, f64)> = path.segments().map(|s| (s, s.arclen(FINE))).collect();
    let mut left = segs.iter().map(|s| s.1).sum::<f64>() * k.clamp(0.0, 1.0);
    for (i, (s, long)) in segs.iter().enumerate() {
        if left <= *long || i + 1 == segs.len() {
            let t = s.inv_arclen(left.min(*long), FINE);
            return Some((s.eval(t), s.to_cubic().deriv().eval(t).to_vec2()));
        }
        left -= long;
    }
    None
}

/// Ngược lại với [`along`]: điểm này cách đuôi mấy phần đường đi.
fn share(path: &BezPath, n: &Near) -> f64 {
    let (mut before, mut all) = (0.0, 0.0);
    for (i, s) in path.segments().enumerate() {
        let long = s.arclen(FINE);
        if i < n.seg {
            before += long;
        } else if i == n.seg {
            before += s.subsegment(0.0..n.t).arclen(FINE);
        }
        all += long;
    }
    if all > 0.0 { before / all } else { 0.0 }
}

// ---- Một đầu của mũi tên

enum Tie {
    Free(Point),
    /// Bám vào một mũi tên đang đi theo hướng này.
    Line(Point, Vec2),
    /// Bám đúng một chỗ trên viền của món có khung này, ở phía này của nó.
    Pin(Point, Rect, Side),
    /// Bám vào món, tự chọn phía.
    Auto(Rect, BezPath),
}

impl Tie {
    fn read<T: Deref<Target = Thing>>(id: Option<&Id>, at: Option<Spot>, get: &impl Fn(&str) -> Option<T>, deep: u8) -> Option<Tie> {
        let Some(id) = id else { return at.map(|p| Tie::Free(point(p))) };
        let t = get(id)?;
        if t.is_link() {
            let (p, way) = along(&lay(&t, get, deep.checked_sub(1)?)?.whole(), at.map_or(0.5, |a| a.x))?;
            return Some(Tie::Line(p, way));
        }
        let (r, deg) = (t.rect(), t.turn());
        Some(match at {
            Some(a) => {
                let p = spin(Spot { x: r.x + a.x * r.w, y: r.y + a.y * r.h }, Spot { x: r.cx(), y: r.cy() }, deg);
                let side = Side::toward(Vec2::new(a.x - 0.5, a.y - 0.5));
                Tie::Pin(point(p), t.bounds(), if deg == 0.0 { side } else { Side::toward(turned(side.out(), deg)) })
            }
            None => Tie::Auto(t.bounds(), edge_of(&t)),
        })
    }

    fn body(&self) -> Option<Rect> {
        match self {
            Tie::Pin(_, r, _) | Tie::Auto(r, _) => Some(*r),
            _ => None,
        }
    }

    /// Điểm mà đầu kia nhắm tới.
    fn aim(&self) -> Point {
        match self {
            Tie::Free(p) | Tie::Line(p, _) | Tie::Pin(p, ..) => *p,
            Tie::Auto(r, _) => Point::new(r.cx(), r.cy()),
        }
    }

    /// Phía đã định sẵn.
    fn fixed(&self) -> Option<Side> {
        if let Tie::Pin(.., side) = self { Some(*side) } else { None }
    }

    /// Chỗ mà đầu kia nhìn vào để chọn phía. Đầu bám cứng thì là một điểm ngay trước mặt nó.
    fn front(&self) -> Rect {
        match self {
            Tie::Auto(r, _) => *r,
            _ => Rect::point(spot(self.aim() + self.fixed().map_or(Vec2::ZERO, Side::out) * 24.0)),
        }
    }

    /// Đi ra từ phía nào khi đầu kia là `to`.
    fn side(&self, to: &Tie) -> Side {
        if let Some(side) = self.fixed() {
            return side;
        }
        let (a, b) = (self.front(), to.front());
        let v = Vec2::new(b.cx() - a.cx(), b.cy() - a.cy());
        let flat = match self {
            // Rời một mũi tên thì đi ngang ra khỏi nó, không chạy dọc theo nó.
            Tie::Line(_, way) => way.y.abs() > way.x.abs(),
            _ => (b.x - a.r()).max(a.x - b.r()) >= (b.y - a.b()).max(a.y - b.b()),
        };
        Side::toward(if flat { Vec2::new(v.x, 0.0) } else { Vec2::new(0.0, if v.y == 0.0 { -1.0 } else { v.y }) })
    }

    /// Nơi đường đi rời khỏi, hoặc chạm vào khi `end`, ở phía `side`. Đầu có hình thì đứng `close`, sát vào món.
    fn meet(&self, side: Side, other: &Tie, end: bool, close: bool) -> Point {
        let Tie::Auto(r, edge) = self else { return self.aim() };
        let level = |v: f64, lo: f64, hi: f64| if hi - lo < 24.0 { (lo + hi) / 2.0 } else { v.min(hi - 12.0).max(lo + 12.0) };
        let (mid, to) = (self.aim(), other.aim());
        // Đuôi rời từ giữa cạnh. Mũi chạm ngang tầm với đuôi nếu cạnh còn đủ dài, để đường đi thẳng.
        let from = match (end, side.flat()) {
            (false, _) => mid,
            (true, true) => Point::new(mid.x, level(to.y, r.y, r.b())),
            (true, false) => Point::new(level(to.x, r.x, r.r()), mid.y),
        };
        // Ghi chú có bóng dưới chân, nên mũi tên ở cạnh dưới đứng xa hơn một chút.
        let gap = match (side, close) {
            (Side::Bottom, false) => 16.0,
            (Side::Bottom, true) => 7.0,
            (Side::Top, false) => 6.0,
            (_, false) => 4.0,
            (_, true) => 1.0,
        };
        leave(edge, from, side.out()).unwrap_or(from) + side.out() * gap
    }
}

// ---- Đầu mũi tên

impl Cap {
    /// Đường vẽ dừng cách đỉnh chừng này, để không chòi ra ngoài đầu. `k` là đầu to gấp mấy cỡ thường.
    fn stop(self, k: f64) -> f64 {
        k * match self {
            Cap::None | Cap::Arrow | Cap::Bar => 0.0,
            Cap::Triangle => 10.0,
            Cap::Circle => 9.0,
            Cap::Diamond => 14.0,
        }
    }

    /// Hình mẫu cho nút chọn: đầu chỉ sang phải với đỉnh ở `tip`, có được tô kín không, và đường vẽ dừng ở đâu.
    pub fn sample(self, tip: Spot) -> (String, bool, f64) {
        let (path, solid) = self.draw(point(tip), Vec2::new(1.0, 0.0), 1.0);
        (path.to_svg(), solid, tip.x - self.stop(1.0))
    }

    /// Đầu có đỉnh ở `tip`, chỉ theo hướng `u`. Kèm theo: hình này được tô kín hay chỉ là nét.
    fn draw(self, tip: Point, u: Vec2, k: f64) -> (BezPath, bool) {
        // Cách đỉnh `back` về phía đuôi, lệch sang bên `aside`.
        let at = |back: f64, aside: f64| trim(tip - u * (back * k) + Vec2::new(-u.y, u.x) * (aside * k));
        let through = |points: &[Point], close: bool| {
            let mut path = BezPath::new();
            for (i, p) in points.iter().enumerate() {
                if i == 0 { path.move_to(*p) } else { path.line_to(*p) }
            }
            if close {
                path.close_path();
            }
            path
        };
        match self {
            Cap::None => (BezPath::new(), true),
            Cap::Triangle => (through(&[at(12.0, 6.0), at(0.0, 0.0), at(12.0, -6.0)], true), true),
            Cap::Diamond => (through(&[at(8.0, 6.0), at(0.0, 0.0), at(8.0, -6.0), at(16.0, 0.0)], true), true),
            Cap::Circle => (kurbo::Circle::new(at(5.5, 0.0), 5.5 * k).to_path(FINE), true),
            Cap::Arrow => (through(&[at(10.0, 7.0), at(0.0, 0.0), at(10.0, -7.0)], false), false),
            Cap::Bar => (through(&[at(0.0, 8.0), at(0.0, -8.0)], false), false),
        }
    }
}

/// Đuôi, mũi, và chúng to gấp mấy cỡ thường.
#[derive(Clone, Copy)]
struct Ends {
    tail: Cap,
    tip: Cap,
    k: f64,
}

// ---- Đường đi

#[derive(Clone, Debug, PartialEq)]
pub struct Wire {
    line: BezPath,
    /// Đường vẽ, dạng SVG. Hai đầu nằm ở `head` nếu là hình tô kín, ở `nib` nếu chỉ là nét.
    pub d: String,
    pub head: String,
    pub nib: String,
    pub span: Rect,
    pub tail: Spot,
    pub tip: Spot,
    /// Rời đuôi và chạm mũi ở phía nào.
    pub sides: (Side, Side),
}

impl Wire {
    /// Mỗi đầu là đỉnh của nó và hướng nó chỉ tới.
    fn new(line: BezPath, tail: (Point, Vec2), tip: (Point, Vec2), ends: Ends, sides: (Side, Side)) -> Wire {
        let (mut head, mut nib, mut all) = (BezPath::new(), BezPath::new(), kurbo::Rect::from_points(trim(tail.0), trim(tip.0)));
        // Mũi tên quá ngắn thì không còn đoạn nào để đo.
        if line.segments().next().is_some() {
            all = all.union(line.bounding_box());
        }
        for ((p, u), cap) in [(tip, ends.tip), (tail, ends.tail)] {
            let (part, solid) = cap.draw(p, u, ends.k);
            if !part.is_empty() {
                all = all.union(part.bounding_box());
                if solid { head.extend(part) } else { nib.extend(part) }
            }
        }
        let first = line.elements().first().and_then(|e| e.end_point()).unwrap_or(tip.0);
        let tail = if ends.tail == Cap::None { first } else { trim(tail.0) };
        let span = Rect::edges(all.x0, all.y0, all.x1, all.y1);
        Wire { d: line.to_svg(), head: head.to_svg(), nib: nib.to_svg(), span, tail: spot(tail), tip: spot(trim(tip.0)), line, sides }
    }

    /// Đường đi tính cả tới đỉnh của hai đầu.
    fn whole(&self) -> BezPath {
        let (tail, tip) = (point(self.tail), point(self.tip));
        let mut path = BezPath::new();
        path.move_to(tail);
        for el in self.line.elements() {
            match *el {
                PathEl::MoveTo(p) if p == tail => {}
                PathEl::MoveTo(p) => path.line_to(p),
                el => path.push(el),
            }
        }
        if path.elements().last().and_then(|e| e.end_point()) != Some(tip) {
            path.line_to(tip);
        }
        path
    }
}

/// Đường của một mũi tên, theo chỗ đang đứng của những thứ nó bám vào. `None` khi một trong số đó không còn.
pub fn wire_of<T: Deref<Target = Thing>>(link: &Thing, get: &impl Fn(&str) -> Option<T>) -> Option<Wire> {
    lay(link, get, DEEP)
}

fn lay<T: Deref<Target = Thing>>(link: &Thing, get: &impl Fn(&str) -> Option<T>, deep: u8) -> Option<Wire> {
    let a = Tie::read(link.from.as_ref(), link.a, get, deep)?;
    let b = Tie::read(link.to.as_ref(), link.b, get, deep)?;
    let (tail, tip) = Cap::both(link);
    // Nét dày thì đầu cũng to lên, nhưng không to nhanh bằng nét.
    let ends = Ends { tail, tip, k: 0.5 + link.thick() / 6.0 };
    Some(match link.way() {
        "straight" => straight(&a, &b, ends),
        way => bent(way == "elbow", &a, &b, ends),
    })
}

fn straight(a: &Tie, b: &Tie, ends: Ends) -> Wire {
    let v = b.aim() - a.aim();
    let u = if v.hypot() > 0.0 { v.normalize() } else { Vec2::new(1.0, 0.0) };
    let meet = |tie: &Tie, u: Vec2, gap: f64| match tie {
        Tie::Auto(_, edge) => leave(edge, tie.aim(), u).unwrap_or(tie.aim()) + u * gap,
        _ => tie.aim(),
    };
    let (s, t) = (meet(a, u, if ends.tail == Cap::None { 5.0 } else { 3.0 }), meet(b, -u, 3.0));
    // Mũi tên quá ngắn thì mũi được chừa chỗ trước, còn bao nhiêu mới tới đuôi.
    let long = (t - s).dot(u).max(0.0);
    let ahead = ends.tip.stop(ends.k).min(long);
    let line = polyline(&[s + u * ends.tail.stop(ends.k).min(long - ahead), t - u * ahead]);
    let side = |tie: &Tie, u: Vec2| tie.fixed().unwrap_or(Side::toward(u));
    Wire::new(line, (s, -u), (t, u), ends, (side(a, u), side(b, -u)))
}

fn bent(elbow: bool, a: &Tie, b: &Tie, ends: Ends) -> Wire {
    let from = a.side(b);
    // Hai đầu cùng tự chọn thì luôn quay mặt vào nhau.
    let to = if matches!((a, b), (Tie::Auto(..) | Tie::Free(_), Tie::Auto(..) | Tie::Free(_))) { from.back() } else { b.side(a) };
    let (first, t) = (a.meet(from, b, false, ends.tail != Cap::None), b.meet(to, a, true, true));
    let (back, ahead) = (ends.tail.stop(ends.k), ends.tip.stop(ends.k));
    let (s, e) = (first + from.out() * back, t + to.out() * ahead);
    let line = if elbow {
        polyline(&corners((s, from, a.body()), (e, to, b.body()), (back.max(ahead) - 10.0).max(0.0)))
    } else {
        // Công thức đường cong của React Flow (xyflow, giấy phép MIT): càng xa càng võng, quay lưng lại thì võng nhẹ.
        let pull = |ahead: f64| if ahead >= 0.0 { ahead / 2.0 } else { 6.25 * (-ahead).sqrt() };
        let least = if to == from.back() { 0.0 } else { 24.0 };
        let (c, d) = (pull((e - s).dot(from.out())).max(least), pull((s - e).dot(to.out())).max(least));
        let mut path = BezPath::new();
        path.move_to(trim(s));
        path.curve_to(trim(s + from.out() * c), trim(e + to.out() * d), trim(e));
        path
    };
    Wire::new(line, (first, -from.out()), (t, -to.out()), ends, (from, to))
}

fn polyline(points: &[Point]) -> BezPath {
    let mut keep: Vec<Point> = vec![];
    for p in points.iter().copied().map(trim) {
        if keep.last().is_some_and(|q| q.distance(p) < 0.5) {
            continue;
        }
        if let [.., o, q] = keep[..]
            && (q - o).cross(p - q).abs() < 0.01
            && (q - o).dot(p - q) > 0.0
        {
            keep.pop();
        }
        keep.push(p);
    }
    let mut path = BezPath::new();
    for (i, p) in keep.into_iter().enumerate() {
        if i == 0 { path.move_to(p) } else { path.line_to(p) }
    }
    path
}

/// Một đầu của đường gấp khúc: điểm, phía đi ra, và khung phải vòng tránh.
type Port = (Point, Side, Option<Rect>);

/// Các góc của đường gấp khúc. Đầu mũi tên dài thì phải đi xa hình thêm `extra` rồi mới rẽ.
fn corners(a: Port, b: Port, extra: f64) -> Vec<Point> {
    let half = |p: Point| Point::new((p.x * 2.0).round() / 2.0, (p.y * 2.0).round() / 2.0);
    let (a, b) = ((half(a.0), a.1, a.2), (half(b.0), b.1, b.2));
    let ((s, from, _), (e, to, _)) = (a, b);
    let turn = |m: Point, n: Point| if from.flat() { Point::new(m.x, n.y) } else { Point::new(n.x, m.y) };
    let ahead = (e - s).dot(from.out());
    if to == from.back() && ahead >= 0.0 {
        // Nhìn thẳng vào nhau: gấp ở chính giữa.
        let m = s + from.out() * (ahead / 2.0);
        return vec![s, m, turn(m, e), e];
    }
    [20.0, 12.0].into_iter().find_map(|gap| around(a, b, gap + extra)).unwrap_or_else(|| {
        let (m, n) = (s + from.out() * 20.0, e + to.out() * 20.0);
        vec![s, m, turn(m, n), n, e]
    })
}

/// Đường ngắn nhất vòng quanh hai món, cách chúng `gap`. `None` khi hai món đứng quá sát nhau.
fn around(a: Port, b: Port, gap: f64) -> Option<Vec<Point>> {
    // Thư viện tính bằng số nguyên, nên đo theo nửa điểm ảnh.
    let whole = |v: f64| (v * 2.0).round() as i32;
    let mut scene = cr::Scene::new();
    for r in [a.2, b.2].into_iter().flatten() {
        let wall = cr::Rect::try_new(whole(r.x - gap), whole(r.y - gap), whole(r.r() + gap), whole(r.b() + gap))?;
        scene.add_obstacle(wall).ok()?;
    }
    let mut port = |(p, side, body): Port| {
        let out = match (side, body) {
            (_, None) => p + side.out() * gap,
            (Side::Left, Some(r)) => Point::new(r.x - gap, p.y),
            (Side::Right, Some(r)) => Point::new(r.r() + gap, p.y),
            (Side::Top, Some(r)) => Point::new(p.x, r.y - gap),
            (Side::Bottom, Some(r)) => Point::new(p.x, r.b() + gap),
        };
        scene.add_port(cr::Port::new(cr::Point::new(whole(out.x), whole(out.y)), side.dir())).ok()
    };
    let (from, to) = (port(a)?, port(b)?);
    let found = cr::route(&scene, from, to, cr::Objective::ShortestThenFewestBends, cr::Search::Ovg).ok()?;
    let inner = found.points.iter().map(|p| Point::new(f64::from(p.x) / 2.0, f64::from(p.y) / 2.0));
    Some([a.0].into_iter().chain(inner).chain([b.0]).collect())
}

// ---- Bám vào

/// Chỗ một đầu mũi tên sẽ bám vào khi con trỏ đang ở gần.
#[derive(Clone, Debug, PartialEq)]
pub struct Hook {
    pub id: Id,
    /// Ghi vào `a` hoặc `b` của mũi tên. Trống là bám cả món, mũi tên tự chọn phía.
    pub at: Option<Spot>,
    /// Điểm bám trên board.
    pub p: Option<Spot>,
    /// Viền sáng lên và những chỗ hút vào, để người dùng thấy.
    pub edge: String,
    pub dots: Vec<Spot>,
}

/// Con trỏ ở `p` thì bám vào đâu. `reach` là khoảng cách còn hút được. Khung và nét bút chỉ bám khi ở sát viền, vì chúng
/// thường bao quanh những món khác.
pub fn hook<T: Deref<Target = Thing>>(all: &[T], p: Spot, reach: f64, skip: impl Fn(&Thing) -> bool) -> Option<Hook> {
    let at = point(p);
    let get = |id: &str| all.iter().map(|t| &**t).find(|t| t.id == id);
    let live = || all.iter().rev().map(|t| &**t).filter(|t| !skip(t));
    let solid = |t: &&Thing| !matches!(t.what(), What::Link | What::Frame | What::Path);
    if let Some(t) = live().filter(solid).find(|t| t.bounds().holds(&Rect::point(p)) && edge_of(t).contains(at)) {
        let r = t.rect();
        return Some(on_item(t, at, reach.min(0.3 * r.w.min(r.h))));
    }
    let mut best: Option<(f64, &Thing, BezPath)> = None;
    for t in live() {
        let r = t.bounds();
        let path = if t.is_link() {
            wire_of(t, &get).map(|w| w.whole())
        } else {
            Rect::edges(r.x - reach, r.y - reach, r.r() + reach, r.b() + reach).holds(&Rect::point(p)).then(|| edge_of(t))
        };
        let Some((path, near)) = path.and_then(|path| nearest(&path, at).map(|n| (path, n))) else { continue };
        // Mũi tên thường chạm vào hình, nên ngang nhau thì bám hình.
        let far = if t.is_link() { near.far * 1.5 } else { near.far };
        if far <= reach && best.as_ref().is_none_or(|b| far < b.0) {
            best = Some((far, t, path));
        }
    }
    let (_, t, path) = best?;
    Some(if t.is_link() { on_wire(t, &path, at, reach) } else { on_item(t, at, reach) })
}

/// Chỗ hút gần con trỏ nhất.
fn pull(dots: &[Point], at: Point, reach: f64) -> Option<(usize, Point)> {
    let best = dots.iter().copied().enumerate().min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)));
    best.filter(|(_, d)| d.distance(at) <= reach * 1.4)
}

fn on_item(t: &Thing, at: Point, reach: f64) -> Hook {
    let (r, edge) = (t.rect(), edge_of(t));
    let dots = middles(t, &edge);
    let p = pull(&dots, at, reach).map(|d| d.1).or_else(|| nearest(&edge, at).filter(|n| n.far <= reach).map(|n| n.p));
    let part = |v: f64, size: f64| if size > 0.0 { (v / size * 1e4).round() / 1e4 } else { 0.5 };
    // Chỗ bám được nhớ theo khung chưa xoay, nên món xoay hay đổi cỡ thì đầu mũi tên vẫn ở đúng chỗ đó.
    let own = |p: Point| spin(spot(p), Spot { x: r.cx(), y: r.cy() }, -t.turn());
    let spots = dots.into_iter().map(spot).collect();
    Hook { id: t.id.clone(), at: p.map(own).map(|p| Spot { x: part(p.x - r.x, r.w), y: part(p.y - r.y, r.h) }), p: p.map(spot), edge: edge.to_svg(), dots: spots }
}

fn on_wire(t: &Thing, path: &BezPath, at: Point, reach: f64) -> Hook {
    let stops = [0.0, 0.5, 1.0];
    let dots: Vec<Point> = stops.iter().filter_map(|k| along(path, *k)).map(|x| x.0).collect();
    let k = match pull(&dots, at, reach) {
        Some((i, _)) => stops[i],
        None => nearest(path, at).map_or(0.5, |n| (share(path, &n) * 1e4).round() / 1e4),
    };
    let p = along(path, k).map(|x| spot(x.0));
    Hook { id: t.id.clone(), at: Some(Spot { x: k, y: 0.0 }), p, edge: path.to_svg(), dots: dots.into_iter().map(spot).collect() }
}

/// Đầu thả tự do mà gần thẳng hàng với đầu kia thì cho thẳng hẳn.
pub fn level(p: Spot, other: Spot, reach: f64) -> Spot {
    let near = |v: f64, to: f64| if (v - to).abs() <= reach { to } else { v };
    Spot { x: near(p.x, other.x), y: near(p.y, other.y) }
}

/// Mũi tên `id` có bám vào `on` không, trực tiếp hay qua những mũi tên khác. Nối ngược lại thì thành vòng.
pub fn leans<T: Deref<Target = Thing>>(id: &str, on: &str, get: &impl Fn(&str) -> Option<T>) -> bool {
    fn seek<T: Deref<Target = Thing>>(id: &str, on: &str, get: &impl Fn(&str) -> Option<T>, deep: u8) -> bool {
        id == on || deep > 0 && get(id).filter(|t| t.is_link()).is_some_and(|t| [&t.from, &t.to].into_iter().flatten().any(|end| seek(end, on, get, deep - 1)))
    }
    seek(id, on, get, DEEP)
}

/// Thứ mà mũi tên bám vào sắp mất: đầu đó đứng lại đúng chỗ đang thấy. `None` khi mũi tên không bám vào thứ nào sắp mất.
pub fn loosen<T: Deref<Target = Thing>>(link: &Thing, get: &impl Fn(&str) -> Option<T>, gone: impl Fn(&Id) -> bool) -> Option<BoardItem> {
    let (from, to) = (link.from.as_ref().is_some_and(&gone), link.to.as_ref().is_some_and(&gone));
    if !from && !to {
        return None;
    }
    let w = wire_of(link, get)?;
    let mut item = link.item.clone();
    if from {
        (item.from, item.a) = (None, Some(w.tail));
    }
    if to {
        (item.to, item.b) = (None, Some(w.tip));
    }
    Some(item)
}

/// Những phía của một món còn trống để thêm mũi tên: `l`, `r`, `b`.
pub fn free_sides(id: &str, all: &[&Thing]) -> String {
    let get = |id: &str| all.iter().copied().find(|t| t.id == id);
    let Some(r) = get(id).map(|t| t.bounds()) else { return String::new() };
    let used = |side: Side| {
        all.iter().filter(|t| t.is_link()).any(|l| {
            let (out, into) = (l.from.as_deref() == Some(id), l.to.as_deref() == Some(id));
            (out || into) && wire_of(l, &get).is_some_and(|w| out && w.sides.0 == side || into && w.sides.1 == side)
        })
    };
    let busy = |x: f64, y: f64| {
        all.iter()
            .filter(|t| t.id != id && !matches!(t.what(), What::Link | What::Path | What::Frame | What::Text))
            .map(|t| t.bounds())
            .any(|q| x > q.x - 12.0 && x < q.r() + 12.0 && y > q.y - 12.0 && y < q.b() + 12.0)
    };
    [('l', Side::Left, r.x - 30.0, r.cy()), ('r', Side::Right, r.r() + 30.0, r.cy()), ('b', Side::Bottom, r.cx(), r.b() + 30.0)]
        .into_iter()
        .filter(|(_, side, x, y)| !busy(*x, *y) && !used(*side))
        .map(|(k, ..)| k)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::ItemKind;

    const fn at(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    const fn p(x: f64, y: f64) -> Spot {
        Spot { x, y }
    }

    fn shape(id: &str, look: &str, r: Rect) -> Thing {
        Thing { item: BoardItem { id: id.into(), kind: ItemKind::Shape, look: look.into(), x: r.x, y: r.y, w: r.w, h: r.h, ..BoardItem::default() }, task: None }
    }

    type End<'a> = (&'a str, Option<Spot>);

    fn link(look: &str, (from, a): End, (to, b): End) -> Thing {
        let id = |id: &str| (!id.is_empty()).then(|| id.to_owned());
        Thing { item: BoardItem { id: "l".into(), kind: ItemKind::Arrow, look: look.into(), from: id(from), to: id(to), a, b, ..BoardItem::default() }, task: None }
    }

    fn drawn(l: &Thing, all: &[Thing]) -> Wire {
        wire_of(l, &|id: &str| all.iter().find(|t| t.id == id)).unwrap()
    }

    #[test]
    fn an_arrow_leaves_from_the_side_that_faces_the_other_item() {
        let all = [shape("a", "rect", at(0.0, 0.0, 100.0, 60.0)), shape("b", "rect", at(200.0, 0.0, 100.0, 60.0)), shape("c", "rect", at(0.0, 200.0, 100.0, 60.0))];
        let d = |look: &str, a: &str, b: &str| drawn(&link(look, (a, None), (b, None)), &all).d;
        assert_eq!(d("curve", "a", "b"), "M104,30 C146.5,30 146.5,30 189,30");
        assert_eq!(d("curve", "b", "a"), "M196,30 C153.5,30 153.5,30 111,30");
        assert_eq!(d("elbow", "a", "c"), "M50,76 L50,189");
        assert_eq!(drawn(&link("straight", ("a", None), ("b", None)), &all).head, "M185,36 L197,30 L185,24 Z");
    }

    #[test]
    fn an_arrow_to_a_missing_item_is_not_drawn() {
        let a = shape("a", "rect", at(0.0, 0.0, 100.0, 60.0));
        assert!(wire_of(&link("curve", ("a", None), ("b", None)), &|id: &str| (id == "a").then_some(&a)).is_none());
    }

    #[test]
    fn an_arrow_touches_the_real_outline() {
        // Nhắm lệch tâm: hình tròn và hình thoi không lấp đầy khung, nên đầu nhọn phải vào sâu hơn khung.
        for look in ["oval", "diamond"] {
            let all = [shape("a", "rect", at(0.0, 0.0, 60.0, 40.0)), shape("b", look, at(200.0, 0.0, 120.0, 120.0))];
            for line in ["curve", "straight", "elbow"] {
                let l = link(line, ("a", None), ("b", None));
                let tip = point(drawn(&l, &all).tip);
                let far = nearest(&edge_of(&all[1]), tip).unwrap().far;
                assert!((0.5..=3.5).contains(&far), "{look} {line}: {far}");
            }
        }
    }

    #[test]
    fn a_pinned_end_stays_on_its_spot_when_the_item_moves_or_grows() {
        let l = link("curve", ("", Some(p(0.0, 0.0))), ("b", Some(p(0.5, 0.0))));
        assert_eq!(drawn(&l, &[shape("b", "oval", at(100.0, 200.0, 80.0, 40.0))]).tip, p(140.0, 200.0));
        assert_eq!(drawn(&l, &[shape("b", "oval", at(300.0, 200.0, 200.0, 90.0))]).tip, p(400.0, 200.0));
    }

    #[test]
    fn an_elbow_goes_around_what_it_joins() {
        let (a, b) = (at(300.0, 0.0, 100.0, 60.0), at(0.0, 10.0, 100.0, 60.0));
        let all = [shape("a", "rect", a), shape("b", "rect", b)];
        for (from, to) in [(p(1.0, 0.5), p(0.0, 0.5)), (p(1.0, 0.5), p(0.5, 1.0)), (p(0.5, 0.0), p(0.5, 0.0)), (p(0.5, 1.0), p(1.0, 0.5))] {
            let w = drawn(&link("elbow", ("a", Some(from)), ("b", Some(to))), &all);
            assert!(w.nib.is_empty());
            let inside = |q: Point| [a, b].iter().any(|r| at(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0).holds(&Rect::point(spot(q))));
            let hits = w.line.segments().any(|s| (0..=40).any(|i| inside(s.eval(f64::from(i) / 40.0))));
            assert!(!hits, "{from:?} {to:?}: {}", w.d);
            assert!(w.line.segments().all(|s| (s.start().x - s.end().x).abs() < 0.01 || (s.start().y - s.end().y).abs() < 0.01), "{}", w.d);
        }
    }

    #[test]
    fn the_pointer_is_pulled_to_the_middle_of_a_side_then_to_the_edge() {
        let all = [shape("a", "round", at(100.0, 100.0, 200.0, 100.0))];
        let hook = |x: f64, y: f64| hook(&all.each_ref(), p(x, y), 14.0, |_| false);
        assert_eq!(hook(308.0, 156.0).unwrap().at, Some(p(1.0, 0.5)));
        assert_eq!(hook(306.0, 124.0).unwrap().at, Some(p(1.0, 0.24)));
        assert_eq!(hook(294.0, 124.0).unwrap().p, Some(p(300.0, 124.0)));
        // Giữa hình thì bám cả hình, xa hình thì không bám.
        assert_eq!(hook(200.0, 150.0).map(|h| (h.at, h.dots.len())), Some((None, 4)));
        assert!(hook(330.0, 150.0).is_none());
    }

    #[test]
    fn a_frame_only_catches_an_arrow_at_its_edge() {
        let mut frame = shape("f", "", at(0.0, 0.0, 600.0, 400.0));
        frame.item.kind = ItemKind::Frame;
        let all = [frame, shape("a", "rect", at(100.0, 100.0, 100.0, 60.0))];
        let id = |x: f64, y: f64| hook(&all.each_ref(), p(x, y), 14.0, |_| false).map(|h| h.id);
        assert_eq!((id(400.0, 300.0), id(596.0, 200.0), id(150.0, 130.0)), (None, Some("f".into()), Some("a".into())));
    }

    #[test]
    fn an_arrow_can_hold_on_to_another_arrow() {
        let mut first = link("straight", ("", Some(p(0.0, 0.0))), ("", Some(p(200.0, 0.0))));
        first.item.id = "one".into();
        let all = [first.clone()];
        let near = |x: f64, y: f64| hook(&all.each_ref(), p(x, y), 14.0, |_| false).and_then(|h| h.at).map(|a| a.x);
        assert_eq!((near(196.0, 4.0), near(104.0, 5.0), near(50.0, 3.0), near(50.0, 30.0)), (Some(1.0), Some(0.5), Some(0.25), None));
        let second = link("curve", ("", Some(p(100.0, 200.0))), ("one", Some(p(0.5, 0.0))));
        assert_eq!(drawn(&second, &all).tip, p(100.0, 0.0));
        first.item.b = Some(p(400.0, 0.0));
        assert_eq!(drawn(&second, &[first]).tip, p(200.0, 0.0));
    }

    #[test]
    fn arrows_tied_in_a_circle_do_not_hang() {
        let (mut a, mut b) = (link("curve", ("", Some(p(0.0, 0.0))), ("b", None)), link("curve", ("", Some(p(9.0, 0.0))), ("a", None)));
        (a.item.id, b.item.id) = ("a".into(), "b".into());
        let all = [a, b];
        let get = |id: &str| all.iter().find(|t| t.id == id);
        assert!(wire_of(&all[0], &get).is_none());
        assert!(leans("a", "b", &get) && !leans("a", "c", &get));
    }

    #[test]
    fn an_end_stays_in_place_when_what_it_held_is_gone() {
        let all = [shape("a", "rect", at(0.0, 0.0, 100.0, 60.0))];
        let l = link("curve", ("a", None), ("", Some(p(300.0, 30.0))));
        let now = loosen(&l, &|id: &str| all.iter().find(|t| t.id == id), |id| id == "a").unwrap();
        assert_eq!((now.from, now.a, now.b), (None, Some(p(104.0, 30.0)), Some(p(300.0, 30.0))));
        assert!(loosen(&l, &|id: &str| all.iter().find(|t| t.id == id), |id| id == "x").is_none());
    }

    #[test]
    fn a_side_with_an_arrow_or_a_neighbour_is_not_free() {
        let box_ = |id, x, y| shape(id, "round", at(x, y, 150.0, 64.0));
        let (a, b, c) = (box_("a", 0.0, 0.0), box_("b", 300.0, 0.0), box_("c", 0.0, 80.0));
        let l = link("curve", ("a", None), ("b", None));
        assert_eq!(free_sides("a", &[&a, &b, &c, &l]), "l");
        assert_eq!(free_sides("b", &[&a, &b, &c, &l]), "rb");
    }

    #[test]
    fn each_end_has_its_own_shape_and_the_line_stops_under_it() {
        let ends = |start: &str, end: &str, size: f64| {
            let mut l = link("straight", ("", Some(p(0.0, 0.0))), ("", Some(p(100.0, 0.0))));
            (l.item.start, l.item.end, l.item.size) = (start.into(), end.into(), size);
            drawn(&l, &[])
        };
        let plain = ends("", "", 0.0);
        assert_eq!((plain.d.as_str(), plain.head.as_str(), plain.nib.as_str()), ("M0,0 L90,0", "M88,6 L100,0 L88,-6 Z", ""));
        assert_eq!((ends("", "none", 0.0).d.as_str(), ends("", "none", 0.0).head.as_str()), ("M0,0 L100,0", ""));
        let both = ends("triangle", "arrow", 0.0);
        assert_eq!((both.d.as_str(), both.head.as_str(), both.nib.as_str()), ("M10,0 L100,0", "M12,-6 L0,0 L12,6 Z", "M90,7 L100,0 L90,-7"));
        // Đuôi có hình thì mũi tên vẫn bắt đầu ở đỉnh của hình đó.
        assert_eq!((both.tail, both.tip), (p(0.0, 0.0), p(100.0, 0.0)));
        assert_eq!(ends("", "", 6.0).d, "M0,0 L85,0");
        // Ngắn quá thì không chừa quá nửa đường.
        let mut short = link("straight", ("", Some(p(0.0, 0.0))), ("", Some(p(6.0, 0.0))));
        short.item.start = "diamond".into();
        assert_eq!(drawn(&short, &[]).d, "M0,0");
    }

    #[test]
    fn an_arrow_holds_on_to_a_turned_shape() {
        let mut box_ = shape("b", "rect", at(100.0, 100.0, 200.0, 40.0));
        box_.item.tilt = 90.0;
        // Hình nằm ngang xoay đứng lên: cạnh phải cũ giờ là cạnh dưới.
        let r = box_.bounds();
        assert_eq!([r.x, r.y, r.w, r.h].map(f64::round), [180.0, 20.0, 40.0, 200.0]);
        let l = link("straight", ("", Some(p(200.0, 400.0))), ("b", Some(p(1.0, 0.5))));
        let w = drawn(&l, &[box_.clone()]);
        assert_eq!((w.tip, w.sides.1), (p(200.0, 220.0), Side::Bottom));
        let hook = hook(&[&box_], p(204.0, 222.0), 14.0, |_| false).unwrap();
        assert_eq!(hook.at, Some(p(1.0, 0.5)));
        let free = drawn(&link("curve", ("", Some(p(200.0, 400.0))), ("b", None)), &[box_]);
        assert!((free.tip.y - 227.0).abs() < 0.1 && free.sides.1 == Side::Bottom, "{:?}", free.tip);
    }

    #[test]
    fn a_loose_end_lines_up_with_the_other_end() {
        assert_eq!(level(p(100.0, 4.0), p(0.0, 0.0), 6.0), p(100.0, 0.0));
        assert_eq!(level(p(100.0, 9.0), p(0.0, 0.0), 6.0), p(100.0, 9.0));
    }
}
