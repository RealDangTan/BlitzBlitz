//! Hình để thử va chạm, và cách xếp các vòng chạm nhau.

use super::{Round, Xy, sheet};
use kit::geo::Rect;
use std::f64::consts::PI;

/// Góc đặt bong bóng thứ hai, độ dẹt, độ sâu của tâm hút.
pub(super) type Look = [f64; 3];

/// Hình tròn khi `r` khác 0, không thì hình chữ nhật.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Shape {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub w: f64,
    pub h: f64,
    pub item: Option<usize>,
}

impl Shape {
    pub fn ball(x: f64, y: f64, r: f64) -> Shape {
        Shape { x, y, r, ..Shape::default() }
    }
    pub fn block(x: f64, y: f64, w: f64, h: f64) -> Shape {
        Shape { x, y, w, h, ..Shape::default() }
    }
    pub fn rect(r: &Rect) -> Shape {
        Shape::block(r.x, r.y, r.w, r.h)
    }
    pub fn frame(&self) -> Rect {
        Rect::edges(self.left(), self.top(), self.right(), self.bottom())
    }
    pub fn round(&self) -> bool {
        self.r != 0.0
    }
    pub fn left(&self) -> f64 {
        if self.round() { self.x - self.r } else { self.x }
    }
    pub fn right(&self) -> f64 {
        if self.round() { self.x + self.r } else { self.x + self.w }
    }
    pub fn top(&self) -> f64 {
        if self.round() { self.y - self.r } else { self.y }
    }
    pub fn bottom(&self) -> f64 {
        if self.round() { self.y + self.r } else { self.y + self.h }
    }
    /// Đổi x với y, để dùng [`shift`] theo chiều dọc.
    pub fn flat(&self) -> Shape {
        Shape { x: self.y, y: self.x, w: self.h, h: self.w, ..*self }
    }
}

/// Như `Math.round`: nửa thì làm tròn lên, kể cả số âm.
pub(super) fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Như `Math.hypot` của trình duyệt, tới từng bit: hai chỗ bằng điểm nhau thì phải chọn đúng chỗ bản vẽ chọn.
pub(super) fn hypot(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    let max = a.max(b);
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut lost) = (0.0, 0.0);
    for n in [a / max, b / max] {
        let add = n * n - lost;
        let next = sum + add;
        lost = (next - sum) - add;
        sum = next;
    }
    sum.sqrt() * max
}

pub(super) fn least(all: impl Iterator<Item = f64>) -> f64 {
    all.fold(f64::INFINITY, f64::min)
}

pub(super) fn most(all: impl Iterator<Item = f64>) -> f64 {
    all.fold(f64::NEG_INFINITY, f64::max)
}

/// Cỡ theo số lần. Bé quá thì không nhỏ hơn mức còn đọc được tên, nhưng ít lần hơn vẫn nhỏ hơn.
pub(super) fn grow(b: f64, min: f64) -> f64 {
    let top = min * 1.15;
    if b >= top { b } else { min + b / top * (top - min) }
}

/// Xếp các vòng bán kính `rs`, vòng đầu ở gốc, sao cho vòng sau chạm vòng trước và chừa chỗ cho tên section.
pub(super) fn pack(rs: &[f64], [turn, wide, deep]: Look, flip: bool, pill: f64) -> Vec<Round> {
    let dir = if flip { -1.0 } else { 1.0 };
    let top = rs[0];
    let pull = dir * top * deep;
    let mut placed = vec![Round { x: 0.0, y: 0.0, r: top }];
    for (i, &r) in rs.iter().enumerate().skip(1) {
        // Chỗ thử, và điểm phạt khi nó chỉ chạm một vòng.
        let mut tries: Vec<(Round, f64)> = vec![];
        if i == 1 {
            tries.push((Round { x: turn.cos() * (top + r), y: dir * turn.sin() * (top + r), r }, f64::NAN));
        } else {
            for (a, p) in placed.iter().enumerate() {
                for k in 0..24 {
                    let t = f64::from(k) * PI / 12.0;
                    tries.push((Round { x: p.x + t.cos() * (p.r + r), y: p.y + t.sin() * (p.r + r), r }, 14.0));
                }
                for q in &placed[a + 1..] {
                    let d = hypot(q.x - p.x, q.y - p.y);
                    let (ra, rb) = (p.r + r, q.r + r);
                    if d > ra + rb || d == 0.0 {
                        continue;
                    }
                    let u = (ra * ra - rb * rb + d * d) / (2.0 * d);
                    let v = (ra * ra - u * u).max(0.0).sqrt();
                    let (ex, ey) = ((q.x - p.x) / d, (q.y - p.y) / d);
                    for s in [1.0, -1.0] {
                        tries.push((Round { x: p.x + ex * u - ey * v * s, y: p.y + ey * u + ex * v * s, r }, 0.0));
                    }
                }
            }
        }
        let free = |c: &Round| !placed.iter().any(|p| hypot(c.x - p.x, c.y - p.y) < c.r + p.r - 0.01);
        let clear = |c: &Round| dir * c.y - c.r > -top + 14.0 || c.x.abs() - c.r > pill / 2.0 + 8.0;
        let cost = |(c, one): &(Round, f64)| hypot(c.x * wide, c.y - pull) + one;
        let best = |list: &[(Round, f64)], first: (Round, f64)| list.iter().fold(first, |a, b| if cost(b) < cost(&a) { *b } else { a });
        let good: Vec<_> = tries.iter().copied().filter(|(c, _)| free(c) && clear(c)).collect();
        let pick = match good.first() {
            Some(first) => best(&good, *first),
            None => best(&tries.iter().copied().filter(|(c, _)| free(c)).collect::<Vec<_>>(), tries[0]),
        };
        placed.push(pick.0);
    }
    placed
}

/// Khoảng phải đẩy `b` sang phải để không chạm `a`.
pub(super) fn shift(a: &Shape, b: &Shape, gap: f64) -> f64 {
    const FAR: f64 = -1e9;
    if a.round() && b.round() {
        let s = a.r + b.r + gap;
        let dy = b.y - a.y;
        return if dy.abs() >= s { FAR } else { a.x - b.x + (s * s - dy * dy).sqrt() };
    }
    if !a.round() && !b.round() {
        return if b.y > a.y + a.h + gap || a.y > b.y + b.h + gap { FAR } else { a.x + a.w + gap - b.x };
    }
    let (c, q) = if a.round() { (a, b) } else { (b, a) };
    let out = (q.y - c.y).max(c.y - q.y - q.h).max(0.0);
    let s = c.r + gap;
    if out >= s {
        return FAR;
    }
    let half = (s * s - out * out).sqrt();
    if a.round() { c.x + half - q.x } else { q.x + q.w - (c.x - half) }
}

/// Mép gần nhất của hai hình cách nhau bao xa. Âm là đang đè nhau.
pub(super) fn gap(a: &Shape, b: &Shape) -> f64 {
    let (dx, dy) = ((a.left() - b.right()).max(b.left() - a.right()), (a.top() - b.bottom()).max(b.top() - a.bottom()));
    match (a.round(), b.round()) {
        (true, true) => hypot(a.x - b.x, a.y - b.y) - a.r - b.r,
        (false, false) if dx < 0.0 && dy < 0.0 => dx.max(dy),
        (false, false) => hypot(dx.max(0.0), dy.max(0.0)),
        (true, false) => reach(b, (a.x, a.y)) - a.r,
        (false, true) => reach(a, (b.x, b.y)) - b.r,
    }
}

/// Từ một điểm tới khối chữ nhật bao xa. 0 khi điểm nằm bên trong.
pub(super) fn reach(q: &Shape, (x, y): Xy) -> f64 {
    hypot((q.left() - x).max(x - q.right()).max(0.0), (q.top() - y).max(y - q.bottom()).max(0.0))
}

/// Kéo hình vào trong mặt canvas.
pub(super) fn inside(s: Shape, size: Xy) -> Shape {
    let all = sheet(size);
    let into = |low: f64, top: f64, from: f64, to: f64| (to - EDGE - top).min(0.0) + (from + EDGE - low).max(0.0);
    Shape { x: s.x + into(s.left(), s.right(), all.x, all.r()), y: s.y + into(s.top(), s.bottom(), all.y, all.b()), ..s }
}

/// Chỗ trống gần `s` nhất cho chính hình đó, cách mọi thứ ít nhất `room`. Dò từng vòng ra xa dần nên lần nào cũng ra cùng
/// một chỗ. Kín hết thì đứng nguyên.
pub(super) fn seek(s: Shape, blocks: &[Shape], room: f64, size: Xy) -> Shape {
    const STEP: f64 = 14.0;
    let s = inside(s, size);
    let all = sheet(size);
    let fits = |q: &Shape| q.left() >= all.x + EDGE && q.top() >= all.y + EDGE && q.right() <= all.r() - EDGE && q.bottom() <= all.b() - EDGE;
    let far = (size.0.max(size.1) / STEP) as i32;
    (0..far)
        .find_map(|n| {
            let sides = (-n..=n).flat_map(|i| [(i, -n), (i, n), (-n, i), (n, i)]);
            sides
                .map(|(i, j)| Shape { x: s.x + f64::from(i) * STEP, y: s.y + f64::from(j) * STEP, ..s })
                .filter(|q| fits(q) && blocks.iter().all(|b| gap(b, q) >= room))
                .min_by(|a, b| hypot(a.x - s.x, a.y - s.y).total_cmp(&hypot(b.x - s.x, b.y - s.y)))
        })
        .unwrap_or(s)
}

/// Bong bóng đè lên thứ đã đứng yên thì nhích ra vừa đủ.
pub(super) fn settle(ball: Shape, blocks: &[Shape], size: Xy) -> Shape {
    let ball = inside(ball, size);
    let clear = |q: &Shape, slip: f64| blocks.iter().all(|b| gap(b, q) >= -slip);
    if clear(&ball, SLIP) {
        return ball;
    }
    let out = |b: &Shape| {
        let near = if b.round() { (b.x, b.y) } else { (ball.x.clamp(b.left(), b.right()), ball.y.clamp(b.top(), b.bottom())) };
        let (dx, dy, d) = (ball.x - near.0, ball.y - near.1, hypot(ball.x - near.0, ball.y - near.1));
        let far = b.r + ball.r;
        let (x, y) = match d {
            0.0 if !b.round() && ball.y < b.y + b.h / 2.0 => (near.0, b.top() - far),
            0.0 if !b.round() => (near.0, b.bottom() + far),
            0.0 => (near.0, near.1 + far),
            d => (near.0 + dx / d * far, near.1 + dy / d * far),
        };
        inside(Shape { x: round(x), y: round(y), ..ball }, size)
    };
    let pushed = blocks.iter().filter(|b| gap(b, &ball) < -SLIP).map(out).filter(|q| clear(q, 1.0));
    pushed.min_by(|a, b| hypot(a.x - ball.x, a.y - ball.y).total_cmp(&hypot(b.x - ball.x, b.y - ball.y))).unwrap_or_else(|| seek(ball, blocks, 0.0, size))
}

/// Mọi thứ đứng cách mép canvas ít nhất chừng này.
pub(super) const EDGE: f64 = 14.0;
/// Chạm nhau ít hơn chừng này thì bỏ qua: các vòng vốn đứng sát nhau, và chỗ đứng đã làm tròn.
pub(super) const SLIP: f64 = 3.0;
