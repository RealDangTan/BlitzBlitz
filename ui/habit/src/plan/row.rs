//! Máy tính, khi chưa ai đặt gì: các section đứng ngang trong một khung cỡ cửa sổ của bản vẽ. Dịch từ phần tính của
//! HabitScreen.dc.html, giữ đúng thứ tự thử để ra cùng một hình.

use super::*;

/// Khung của bản vẽ. Chừa thanh trên cùng và khay công cụ như trên đó, để hình ra y như cũ.
pub(super) const FRAME: Xy = (1366.0, 900.0);
const TOP: f64 = 84.0;
const FOOT: f64 = 120.0;

/// Một dáng đã thử, và bề ngang, bề cao của nó.
type Tried = (Vec<Round>, Xy);

/// `Fair`: dáng quen thuộc, một to ở trên. `Slim`, `Thin`: chọn cho mỗi section dáng hẹp nhất mà vẫn vừa chiều cao.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Fair,
    Full,
    Slim,
    Thin,
}

impl Mode {
    fn looks(self) -> &'static [Look] {
        match self {
            Mode::Fair => &[[0.62, 1.1, 1.6]],
            Mode::Full => &[[1.0, 1.1, 2.0]],
            Mode::Slim => &[[0.62, 1.1, 1.6], [1.05, 1.1, 1.6], [1.4, 1.1, 1.3], [0.4, 1.0, 0.9]],
            Mode::Thin => &[
                [0.62, 1.1, 1.6],
                [1.05, 1.1, 1.6],
                [0.4, 1.0, 0.9],
                [1.4, 1.1, 1.3],
                [1.25, 2.4, 2.0],
                [1.1, 3.4, 2.6],
                [1.35, 3.4, 3.2],
            ],
        }
    }

    fn bonus(self) -> f64 {
        match self {
            Mode::Slim => 0.0,
            Mode::Thin => -0.16,
            _ => 0.06,
        }
    }
}

/// Một khối trong hàng ngang: section, hoặc ghi chú đứng bên trái section.
#[derive(Default)]
struct Block {
    shapes: Vec<Shape>,
    ox: f64,
    group: Option<Packed>,
}

struct Packed {
    index: usize,
    spots: Vec<Round>,
    oy: f64,
    pill: f64,
}

impl Ask {
    pub(super) fn row(&self, k: f64) -> Draft {
        let near: Vec<usize> = (0..self.items.len()).filter(|i| self.groups.iter().any(|g| self.items[*i].near.as_ref() == Some(&g.id))).collect();
        let only = |left: bool| near.iter().copied().filter(|i| self.items[*i].left == left).collect::<Vec<_>>();
        let sides = if near.is_empty() { vec![vec![]] } else { vec![near.clone(), only(false), only(true), vec![]] };
        let mut best: Option<(f64, Draft)> = None;
        for mode in [Mode::Fair, Mode::Full, Mode::Slim, Mode::Thin] {
            for stick in &sides {
                let extra = stick.len() as f64 * 0.09 + mode.bonus();
                let mut s = 1.0;
                while s > 0.3 && best.as_ref().is_none_or(|(score, _)| s + extra > *score) {
                    if let Some(d) = self.arrange(&self.groups, k * s, mode, stick, false) {
                        best = Some((s + extra, d));
                        break;
                    }
                    s -= 0.02;
                }
            }
        }
        if let Some((_, draft)) = best {
            return draft;
        }
        // Quá chật: cho bong bóng nhỏ thêm một chút trước khi chịu để chúng đè nhau.
        let tight = |q: f64| {
            let mut all = self.groups.clone();
            all.iter_mut().flat_map(|g| &mut g.list).for_each(|b| b.min *= q);
            all
        };
        [0.96, 0.92, 0.88]
            .into_iter()
            .find_map(|q| self.arrange(&tight(q), k * 0.3, Mode::Thin, &[], false))
            .or_else(|| self.arrange(&tight(0.88), k * 0.3, Mode::Thin, &[], true))
            .unwrap_or_default()
    }

    /// Xếp với một cỡ và một dáng cho trước. `None` khi không vừa; `force` thì luôn ra một cách.
    fn arrange(&self, groups: &[Cluster], k: f64, mode: Mode, stick: &[usize], force: bool) -> Option<Draft> {
        const SLACK: [f64; 6] = [0.36, 0.5, 0.12, 0.6, 0.3, 0.5];
        let (w, h) = FRAME;
        let room = h - FOOT - TOP;
        let mut row: Vec<Block> = vec![];
        for (i, g) in groups.iter().enumerate() {
            let rs: Vec<f64> = g.list.iter().map(|b| grow(k * b.n.sqrt(), b.min) + RING).collect();
            let mine = |left: bool| stick.iter().copied().find(|s| self.items[*s].near.as_ref() == Some(&g.id) && self.items[*s].left == left);
            let (above, beside) = (mine(false), mine(true));
            let tall = above.map_or(0.0, |n| self.items[n].h + 16.0);
            let size = |q: &[Round]| {
                let wide = most(q.iter().map(|p| p.x + p.r)) - least(q.iter().map(|p| p.x - p.r));
                (wide, most(q.iter().map(|p| p.y + p.r)) - least(q.iter().map(|p| p.y - p.r)) + 66.0 + tall)
            };
            let turns = |l: &Look| if g.flip { vec![[2.05, l[1], l[2]], [PI - l[0], l[1], l[2]]] } else { vec![*l] };
            let mut tries: Vec<Tried> = vec![];
            for look in mode.looks().iter().flat_map(turns) {
                let q = pack(&rs, look, g.flip, g.pill);
                let z = size(&q);
                tries.push((q, z));
                if matches!(mode, Mode::Fair | Mode::Full) {
                    break;
                }
            }
            let fits = |t: &&Tried| t.1.1 <= room;
            let slim = |a, b| {
                let (one, two): (&Tried, &Tried) = (a, b);
                if two.1.0 < one.1.0 - 4.0 { two } else { one }
            };
            let spots = tries.iter().filter(fits).reduce(slim).or_else(|| tries.iter().reduce(slim))?.0.clone();

            let flip = if g.flip { 1.0 } else { -1.0 };
            let pill_y = flip * (rs[0] - RING + HALO + 8.0);
            let pill = Shape::block(-g.pill / 2.0, pill_y - PILL / 2.0, g.pill, PILL);
            let mut shapes: Vec<Shape> = spots.iter().map(|p| Shape::ball(p.x, p.y, p.r - RING + HALO)).collect();
            let (x0, x1) = (least(shapes.iter().map(Shape::left)), most(shapes.iter().map(Shape::right)));
            let mut y0 = least(shapes.iter().map(Shape::top)).min(pill.top());
            let y1 = most(shapes.iter().map(Shape::bottom)).max(pill.bottom());
            let above = above.map(|n| {
                let it = &self.items[n];
                let mut q = Shape { item: Some(n), ..Shape::block((x0 + x1) / 2.0 - 20.0 - it.w / 2.0 - 8.0, 0.0, it.w + 16.0, it.h + 12.0) };
                q.y = y0 - q.h - 4.0;
                // Hạ ảnh xuống tới khi sắp chạm tên hoặc bong bóng.
                let mut t = q.y;
                while t < y1 {
                    let z = Shape { y: t, ..q };
                    let on_pill = z.y + z.h > pill.y - 4.0 && z.y < pill.y + 44.0 && z.x < pill.x + pill.w && pill.x < z.x + z.w;
                    if on_pill || shapes.iter().any(|c| gap(c, &z) < 8.0) {
                        break;
                    }
                    q.y = t;
                    t += 6.0;
                }
                y0 = y0.min(q.y);
                q
            });
            shapes.push(pill);
            shapes.extend(above);
            let high = y1 - y0;
            if high > room && !force {
                return None;
            }
            let oy = TOP + (room - high).max(0.0) * SLACK[i % SLACK.len()] - y0;
            shapes.iter_mut().for_each(|q| q.y += oy);
            if let Some(n) = beside {
                let it = &self.items[n];
                let q = Shape { item: Some(n), ..Shape::block(0.0, oy + y0 + 4.0, it.w + 12.0, it.h + 14.0) };
                row.push(Block { shapes: vec![q], ..Block::default() });
            }
            row.push(Block { shapes, group: Some(Packed { index: i, spots, oy, pill: pill_y }), ..Block::default() });
        }

        let mut far: f64 = 0.0;
        for i in 0..row.len() {
            let (done, rest) = row.split_at_mut(i);
            let m = &mut rest[0];
            let mut x = 22.0 - least(m.shapes.iter().map(Shape::left));
            for p in done.iter() {
                for a in &p.shapes {
                    for b in &m.shapes {
                        x = x.max(shift(a, b, 5.0));
                    }
                }
            }
            m.shapes.iter_mut().for_each(|q| q.x += x);
            m.ox = x;
            far = far.max(most(m.shapes.iter().map(Shape::right)));
        }
        let spare = w - 14.0 - far;
        if spare < 0.0 && !force {
            return None;
        }
        let ends = if spare < 0.0 { 0.0 } else { 1.0 };
        let steps = row.len() as f64 + ends;
        for (i, m) in row.iter_mut().enumerate() {
            let d = spare * (i as f64 + ends) / steps;
            m.ox += d;
            m.shapes.iter_mut().for_each(|q| q.x += d);
        }

        let mut out = Draft { size: FRAME, ..Draft::default() };
        for m in &row {
            for q in &m.shapes {
                if let Some(n) = q.item {
                    out.items.insert(self.items[n].id.clone(), (q.x + q.w / 2.0, q.y + q.h / 2.0));
                }
            }
            let Some(p) = &m.group else { continue };
            let g = &groups[p.index];
            for (ball, spot) in g.list.iter().zip(&p.spots) {
                out.at.insert(ball.id.clone(), Round { x: spot.x + m.ox, y: spot.y + p.oy, r: spot.r - RING });
            }
            out.pills.insert(g.id.clone(), (m.ox, p.oy + p.pill));
        }
        Some(out)
    }
}
