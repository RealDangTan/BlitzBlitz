//! Điện thoại, khi chưa ai đặt gì: các section nối nhau từ trên xuống.

use super::*;

/// Cụm đang có dáng được rộng hơn khung chừng này. Canvas kéo và thu nhỏ được, nên lấn ra một chút không mất gì.
const SPARE: f64 = 24.0;

/// Mỗi cụm: chỗ đứng của nó, và ghi chú đi cùng.
type Stood = (Xy, Vec<Shape>);

impl Ask {
    /// Khung rộng `wide`, cao bao nhiêu cũng được. `about` là khoảng thời gian đang xem, vì mỗi khoảng nhớ dáng riêng.
    pub(super) fn stack(&self, mut k: f64, looks: &mut Looks, about: &str) -> Draft {
        let w = self.wide;
        let mut sets = vec![];
        for i in 0..24 {
            sets = self.groups.iter().enumerate().map(|(n, g)| cluster(g, k, w - 8.0, n % 2 == 1, looks, about)).collect::<Vec<_>>();
            if i == 23 || sets.iter().all(|c| c.fits) {
                break;
            }
            k *= 0.95;
        }

        let mut done: Vec<Shape> = vec![];
        let mut stood: Vec<Stood> = vec![];
        for (i, (c, g)) in sets.iter().zip(&self.groups).enumerate() {
            let dx = (w - c.w) * if i % 2 == 1 { 0.72 } else { 0.28 } - c.x0;
            let mut mine: Vec<Shape> = c.shapes.iter().map(|q| Shape { x: q.x + dx, ..*q }).collect();
            let mut dy = 14.0 - least(mine.iter().map(Shape::top));
            for a in &done {
                let gap = if a.item.is_some() { 12.0 } else { 16.0 };
                for b in &mine {
                    dy = dy.max(shift(&a.flat(), &b.flat(), gap));
                }
            }
            mine.iter_mut().for_each(|q| q.y += dy);
            done.extend(&mine);
            let (y0, y1, cx) = (least(mine.iter().map(Shape::top)), most(mine.iter().map(Shape::bottom)), mine[0].x);
            let mut foot = y1;
            let mut notes = vec![];
            for (n, it) in self.items.iter().enumerate().filter(|(_, it)| it.near.as_ref() == Some(&g.id)) {
                let (iw, ih) = (it.w + 10.0, it.h + 14.0);
                let mut best: Option<(f64, Shape)> = None;
                let mut v = y0;
                while v <= foot + 20.0 {
                    let mut x = 10.0;
                    while x + iw <= w - 8.0 {
                        let q = Shape::block(x, v, iw, ih);
                        let under = if (x + iw / 2.0 - cx).abs() < 60.0 { 12.0 } else { 0.0 };
                        let cost = (v + ih - y1).max(0.0) * 4.0 + (v + ih / 2.0 - (y0 + y1) / 2.0).abs() * 0.2 + under;
                        if best.is_none_or(|(old, _)| cost < old) && done.iter().all(|b| gap(b, &q) >= 6.0) {
                            best = Some((cost, q));
                        }
                        x += 8.0;
                    }
                    v += 8.0;
                }
                let q = Shape { item: Some(n), ..best.map_or(Shape::block(10.0, foot + 12.0, iw, ih), |(_, q)| q) };
                foot = foot.max(q.bottom());
                done.push(q);
                notes.push(q);
            }
            stood.push(((dx, dy), notes));
        }

        let mut out = Draft { size: (w, most(done.iter().map(Shape::bottom)).max(0.0) + 14.0), ..Draft::default() };
        for ((c, g), ((dx, dy), notes)) in sets.iter().zip(&self.groups).zip(&stood) {
            for (ball, p) in g.list.iter().zip(&c.spots) {
                out.at.insert(ball.id.clone(), Round { x: p.x + dx, y: p.y + dy, r: p.r - RING });
            }
            out.pills.insert(g.id.clone(), (c.spots[0].x + dx, c.pill + dy));
            for q in notes {
                if let Some(n) = q.item {
                    out.items.insert(self.items[n].id.clone(), (q.x + q.w / 2.0, q.y + q.h / 2.0));
                }
            }
        }
        out
    }
}

/// Một section trên điện thoại, chưa đặt vào canvas.
struct Bunch {
    spots: Vec<Round>,
    shapes: Vec<Shape>,
    pill: f64,
    x0: f64,
    w: f64,
    h: f64,
    look: Look,
    fits: bool,
}

/// Bong bóng to nhất đứng đầu; thử nhiều dáng rồi lấy dáng thấp nhất mà vẫn vừa bề ngang. Có dáng rồi thì giữ, kể cả khi
/// hơi rộng hơn khung: ghi thêm một ngày không đáng để cả cụm đổi chỗ.
fn cluster(g: &Cluster, k: f64, room: f64, odd: bool, looks: &mut Looks, about: &str) -> Bunch {
    let rs: Vec<f64> = g.list.iter().map(|b| grow(k * b.n.sqrt(), b.min) + RING).collect();
    let edge = HALO - RING;
    let make = |look: Look| {
        let mut spots = pack(&rs, look, false, g.pill);
        if odd {
            spots.iter_mut().for_each(|p| p.x = -p.x);
        }
        let pill = -(rs[0] + edge + 10.0);
        let mut shapes: Vec<Shape> = spots.iter().map(|p| Shape::ball(p.x, p.y, p.r + edge)).collect();
        let low = most(shapes.iter().map(Shape::bottom));
        shapes.push(Shape::block(spots[0].x - g.pill / 2.0, pill - PILL / 2.0, g.pill, PILL));
        let (x0, x1) = (least(shapes.iter().map(Shape::left)), most(shapes.iter().map(Shape::right)));
        Bunch { spots, shapes, pill, x0, w: x1 - x0, h: low - pill + PILL / 2.0, look, fits: x1 - x0 <= room }
    };
    let name = g.list.iter().fold(about.to_owned(), |all, b| all + "," + &b.id);
    let mut best = looks.get(&name).map(|l| make(*l)).filter(|c| c.w <= room + SPARE).map(|c| Bunch { fits: true, ..c });
    if best.is_none() {
        for turn in [-0.2, 0.1, 0.4, 0.7, 1.0, 1.3, 1.57] {
            for wide in [0.5, 1.0, 1.6] {
                for deep in [0.0, 0.7, 1.4] {
                    let c = make([turn, wide, deep]);
                    let better = match &best {
                        None => true,
                        Some(b) if c.fits => !b.fits || c.h < b.h - 2.0,
                        Some(b) => !b.fits && c.w < b.w,
                    };
                    if better {
                        best = Some(c);
                    }
                }
            }
        }
    }
    let best = best.unwrap_or_else(|| make([0.4, 1.0, 0.7]));
    if best.fits {
        looks.insert(name, best.look);
    }
    best
}
