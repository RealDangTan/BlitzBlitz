//! Chỗ đứng của mọi thứ trên canvas Habit. Chỉ có số vào và số ra, không đụng tới trang.
//!
//! | File | Có gì |
//! |---|---|
//! | `row`, `stack` | Chưa ai đặt gì thì app tự xếp: hàng ngang trên máy tính, chồng dọc trên điện thoại |
//! | `shapes` | Va chạm, tìm chỗ trống, đẩy nhẹ ra |
//! | `window` | Camera: vừa màn hình, chặn ở mép, dời cho thấy một chỗ |
//!
//! Người dùng đã kéo một thứ thì mọi thứ có chỗ lưu sẵn, và máy nào cũng đọc đúng chỗ đó.

mod row;
mod shapes;
mod stack;
mod window;

use kit::geo::{Rect, bound};
use shapes::*;
use std::collections::BTreeMap;
use std::f64::consts::PI;
pub use window::{LEAST, Window};

/// Bong bóng ma khi đang tạo habit mới.
pub const GHOST: &str = "ghost";
/// Phần giữa của mặt canvas, chung cho mọi máy: app tự xếp ở đây, và chỗ đã lưu tính từ góc trên trái của nó. Nhiều thứ
/// quá thì cao thêm.
const WIDE: f64 = 3200.0;
const HIGH: f64 = 2400.0;
/// Quanh phần giữa còn chừng này chỗ ở mỗi bên. Đủ rộng để thu nhỏ hết cỡ vẫn không thấy mép.
const AROUND: Xy = (6400.0, 4800.0);
/// Nền mềm rộng hơn bong bóng chừng này.
const HALO: f64 = 26.0;
/// Khe quanh bong bóng, vừa đủ cho vòng hôm nay.
const RING: f64 = 12.0;
/// Bề cao của tên section.
const PILL: f64 = 40.0;
/// Dải màu cạnh ghi chú đang sửa: bề ngang, bề cao, và khe giữa nó với tờ giấy, vừa đủ cho nút xóa và tay nắm.
const PAINTS: (f64, f64, f64) = (238.0, 49.0, 24.0);
/// Bong bóng to nhất có bán kính cỡ này. Không theo cỡ cửa sổ, nên máy nào cũng thấy cùng một hình.
const TOP: f64 = 104.0;

pub type Xy = (f64, f64);

/// Cả mặt canvas, tính từ góc trên trái của phần giữa. Mọi thứ đứng trong này, và khung nhìn cũng không ra khỏi đây.
pub fn sheet((w, h): Xy) -> Rect {
    Rect { x: -AROUND.0, y: -AROUND.1, w: w + 2.0 * AROUND.0, h: h + 2.0 * AROUND.1 }
}

/// Một bong bóng: số ngày đã làm đủ và bán kính nhỏ nhất còn đọc được tên.
#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    pub id: String,
    pub n: f64,
    pub min: f64,
    /// Lệch bao xa so với tên section của nó.
    pub at: Option<Xy>,
}

/// Một section, bong bóng to nhất đứng đầu.
#[derive(Clone, Debug, PartialEq)]
pub struct Cluster {
    pub id: String,
    /// Tên nằm dưới thay vì trên, khi app tự xếp.
    pub flip: bool,
    /// Bề ngang của tên.
    pub pill: f64,
    pub list: Vec<Ball>,
    /// Tâm của tên.
    pub at: Option<Xy>,
}

/// Ghi chú hoặc ảnh.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub w: f64,
    pub h: f64,
    pub near: Option<String>,
    /// Chưa kéo đi đâu thì ghi chú đứng bên trái section, ảnh đứng trên.
    pub left: bool,
    /// Góc trên trái.
    pub at: Option<Xy>,
    /// Chỗ cũ theo tỉ lệ khung máy tính, từ lúc màn này chưa là canvas.
    pub hint: Option<Xy>,
}

/// Bong bóng ma mà người dùng đã chọn chỗ.
#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub group: String,
    pub min: f64,
    pub at: Xy,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    /// Điện thoại: bề ngang khung. 0 là máy tính.
    pub wide: f64,
    /// Khoảng đang xem dài mấy ngày. Làm đủ hết thì bong bóng to hết cỡ, nên mới làm ít ngày thì còn nhỏ.
    pub days: f64,
    pub groups: Vec<Cluster>,
    pub items: Vec<Item>,
    pub ghost: Option<Ghost>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Round {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// Nền tròn mềm phía sau bong bóng.
#[derive(Clone, Debug, PartialEq)]
pub struct Halo {
    pub id: String,
    pub group: String,
    /// Bong bóng đứng trên nền này. Trống khi nó chỉ lấp khe.
    pub ball: String,
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Bề ngang, bề cao của phần giữa. Cả mặt canvas là [`sheet`].
    pub size: Xy,
    /// Người dùng đã đặt chỗ. Chưa thì app đang tự xếp.
    pub placed: bool,
    pub at: BTreeMap<String, Round>,
    pub halos: Vec<Halo>,
    pub pills: BTreeMap<String, Rect>,
    pub items: BTreeMap<String, Rect>,
}

/// Dáng đã chọn cho từng cụm trên điện thoại, để ghi thêm một lần không làm cả cụm đổi chỗ.
pub type Looks = BTreeMap<String, Look>;

/// Chỗ đang tính, chưa làm tròn. Tên section, ghi chú và ảnh ghi theo tâm.
#[derive(Default)]
struct Draft {
    size: Xy,
    at: BTreeMap<String, Round>,
    items: BTreeMap<String, Xy>,
    pills: BTreeMap<String, Xy>,
}

impl Draft {
    /// Dời hình app tự xếp vào giữa mặt canvas.
    fn centered(mut self) -> Draft {
        let size = (WIDE, HIGH.max(self.size.1 + 200.0));
        let (dx, dy) = (round((size.0 - self.size.0) / 2.0), round((size.1 - self.size.1) / 2.0));
        self.at.values_mut().for_each(|p| (p.x, p.y) = (p.x + dx, p.y + dy));
        self.items.values_mut().chain(self.pills.values_mut()).for_each(|p| *p = (p.0 + dx, p.1 + dy));
        Draft { size, ..self }
    }
}

impl Cluster {
    fn pill_at(&self, (x, y): Xy) -> Shape {
        Shape::block(x - self.pill / 2.0, y - PILL / 2.0, self.pill, PILL)
    }
}

impl Item {
    fn at(&self, (x, y): Xy) -> Shape {
        Shape::block(x - self.w / 2.0, y - self.h / 2.0, self.w, self.h)
    }
}

fn mid(q: &Shape) -> Xy {
    (q.x + q.w / 2.0, q.y + q.h / 2.0)
}

/// Giữa những gì đang có, hoặc giữa mặt canvas khi chưa có gì.
fn heart(all: &[Shape], size: Xy) -> Xy {
    bound(all.iter().map(Shape::frame)).map_or((size.0 / 2.0, size.1 / 2.0), |r| (r.cx(), r.cy()))
}

impl Ask {
    /// Bán kính của một ngày làm đủ. Càng nhiều ngày thì mỗi ngày càng nhỏ, để cả canvas không phình mãi.
    fn unit(&self) -> f64 {
        let nums = || self.groups.iter().flat_map(|g| g.list.iter().map(|b| b.n));
        (25.0 * (122.0 / nums().sum::<f64>().max(1.0)).sqrt()).min(TOP / most(nums()).max(self.days).max(9.0).sqrt())
    }

    pub fn plan(&self, looks: &mut Looks, about: &str) -> Plan {
        let k = self.unit();
        let placed = self.groups.iter().any(|g| g.at.is_some() || g.list.iter().any(|b| b.at.is_some())) || self.items.iter().any(|i| i.at.is_some());
        let draft = match placed {
            true => self.placed(k),
            false if self.wide > 0.0 => self.stack(k, looks, about).centered(),
            false => self.row(k).centered(),
        };
        Plan { placed, ..self.finish(draft) }
    }

    /// Đặt mọi thứ vào chỗ đã lưu. Thứ chưa có chỗ thì đứng gần section của nó, và không bao giờ đẩy thứ đã có chỗ.
    fn placed(&self, k: f64) -> Draft {
        let size = |b: &Ball| grow(k * b.n.sqrt(), b.min) + RING;
        // To trước nhỏ sau, và không dựa vào thứ tự nào chỉ máy này có.
        let sorted = |mut all: Vec<(Shape, String)>| {
            all.sort_by(|a, b| b.0.r.total_cmp(&a.0.r).then_with(|| a.1.cmp(&b.1)));
            all
        };
        let low = self.groups.iter().filter_map(|g| g.at.map(|at| (g, at))).flat_map(|(g, at)| {
            let balls = g.list.iter().filter_map(move |b| b.at.map(|p| at.1 + p.1 + size(b)));
            balls.chain([at.1 + PILL / 2.0])
        });
        let low = most(low.chain(self.items.iter().filter_map(|i| i.at.map(|at| at.1 + i.h))));
        let mut out = Draft { size: (WIDE, HIGH.max(low + 60.0)), ..Draft::default() };
        let area = out.size;

        let mut blocks = vec![];
        for (g, at) in self.groups.iter().filter_map(|g| g.at.map(|at| (g, at))) {
            let q = inside(g.pill_at(at), area);
            out.pills.insert(g.id.clone(), mid(&q));
            blocks.push(q);
        }
        let mut notes = vec![];
        for (i, at) in self.items.iter().filter_map(|i| i.at.map(|at| (i, at))) {
            let q = inside(Shape::block(at.0, at.1, i.w, i.h), area);
            out.items.insert(i.id.clone(), mid(&q));
            notes.push(q);
        }
        let stand = |out: &mut Draft, blocks: &mut Vec<Shape>, q: Shape, id: String| {
            out.at.insert(id, Round { x: q.x, y: q.y, r: q.r - RING });
            blocks.push(q);
        };
        let saved = self.groups.iter().filter(|g| g.at.is_some()).flat_map(|g| {
            let (x, y) = out.pills[&g.id];
            g.list.iter().filter_map(move |b| b.at.map(|p| (Shape::ball(x + p.0, y + p.1, size(b)), b.id.clone())))
        });
        for (q, id) in sorted(saved.collect()) {
            let q = settle(q, &blocks, area);
            stand(&mut out, &mut blocks, q, id);
        }
        blocks.extend(&notes);

        // Section chưa có chỗ: tìm chỗ trống cho cả cụm.
        for g in self.groups.iter().filter(|g| g.at.is_none()) {
            let all = sorted(g.list.iter().map(|b| (Shape::ball(0.0, 0.0, size(b)), b.id.clone())).collect());
            let rs: Vec<f64> = all.iter().map(|(q, _)| q.r).collect();
            let spots = pack(&rs, [0.62, 1.1, 1.6], false, g.pill);
            let up = rs[0] - RING + HALO + 8.0;
            let own = |id: &str| g.list.iter().find(|b| b.id == id).and_then(|b| b.at);
            let balls: Vec<(Shape, String)> = all
                .into_iter()
                .zip(&spots)
                .map(|((q, id), p)| {
                    let (x, y) = own(&id).unwrap_or((p.x, p.y + up));
                    (Shape { x, y, ..q }, id)
                })
                .collect();
            let pill = g.pill_at((0.0, 0.0));
            let shapes = || balls.iter().map(|(q, _)| q).chain([&pill]);
            let (x0, y0) = (least(shapes().map(Shape::left)), least(shapes().map(Shape::top)));
            let whole = Shape::block(0.0, 0.0, most(shapes().map(Shape::right)) - x0, most(shapes().map(Shape::bottom)) - y0);
            let (cx, cy) = heart(&blocks, area);
            let to = seek(Shape { x: cx - whole.w / 2.0, y: cy - whole.h / 2.0, ..whole }, &blocks, HALO, area);
            let (dx, dy) = (to.x - x0, to.y - y0);
            out.pills.insert(g.id.clone(), (dx, dy));
            blocks.push(g.pill_at((dx, dy)));
            for (q, id) in balls {
                let q = settle(Shape { x: q.x + dx, y: q.y + dy, ..q }, &blocks, area);
                stand(&mut out, &mut blocks, q, id);
            }
        }

        // Habit chưa có chỗ: chỗ trống gần tên section nhất.
        let lost = self.groups.iter().filter(|g| g.at.is_some()).flat_map(|g| {
            let (x, y) = out.pills[&g.id];
            g.list.iter().filter(|b| b.at.is_none()).map(move |b| (Shape::ball(x, y + PILL / 2.0 + size(b) + 4.0, size(b)), b.id.clone()))
        });
        for (q, id) in sorted(lost.collect()) {
            let q = seek(q, &blocks, 1.0, area);
            stand(&mut out, &mut blocks, q, id);
        }
        out
    }

    /// Phần chung: ghi chú còn thiếu chỗ, bong bóng ma, nền mềm, và làm tròn.
    fn finish(&self, d: Draft) -> Plan {
        let ball = |p: &Round| Shape::ball(p.x, p.y, p.r + RING);
        let mut blocks: Vec<Shape> = self.groups.iter().filter_map(|g| d.pills.get(&g.id).map(|at| g.pill_at(*at))).collect();
        blocks.extend(d.at.values().map(ball));
        blocks.extend(self.items.iter().filter_map(|i| d.items.get(&i.id).map(|at| i.at(*at))));

        let mut out = Plan { size: d.size, ..Plan::default() };
        let whole = |q: &Shape| Rect { x: round(q.x), y: round(q.y), w: q.w, h: q.h };
        for i in &self.items {
            let q = d.items.get(&i.id).map(|at| i.at(*at)).unwrap_or_else(|| {
                let wish = match i.near.as_ref().and_then(|n| d.pills.get(n)) {
                    Some((x, y)) if i.left => (x - 200.0, y + 60.0),
                    Some((x, y)) => (*x, y - 60.0 - i.h / 2.0),
                    None => match i.hint {
                        Some((x, y)) => (d.size.0 / 2.0 + (x - 0.5) * row::FRAME.0, d.size.1 / 2.0 + (y - 0.5) * row::FRAME.1),
                        None => heart(&blocks, d.size),
                    },
                };
                let q = seek(i.at(wish), &blocks, 14.0, d.size);
                blocks.push(q);
                q
            });
            out.items.insert(i.id.clone(), whole(&q));
        }
        out.pills = self.groups.iter().filter_map(|g| Some((g.id.clone(), whole(&g.pill_at(*d.pills.get(&g.id)?))))).collect();

        let bed = |out: &mut Plan, group: &str, id: &str, p: Round| {
            let p = Round { x: round(p.x), y: round(p.y), r: round(p.r) };
            out.at.insert(id.into(), p);
            out.halos.push(Halo { id: id.into(), group: group.into(), ball: id.into(), x: p.x, y: p.y, r: p.r + HALO });
        };
        for g in &self.groups {
            for b in &g.list {
                if let Some(p) = d.at.get(&b.id) {
                    bed(&mut out, &g.id, &b.id, *p);
                }
            }
        }
        if let Some(g) = &self.ghost {
            let q = settle(Shape::ball(g.at.0, g.at.1, g.min + RING), &blocks, d.size);
            bed(&mut out, &g.group, GHOST, Round { x: q.x, y: q.y, r: g.min });
        }
        let gaps: Vec<Halo> = self.groups.iter().flat_map(|g| fill(&out.halos, &g.id)).collect();
        out.halos.extend(gaps);
        out
    }
}

/// Khe giữa ba bong bóng sát nhau cũng tô nền, để cả cụm liền một mảng.
fn fill(halos: &[Halo], group: &str) -> Vec<Halo> {
    let balls: Vec<Round> = halos.iter().filter(|h| h.group == group).map(|h| Round { x: h.x, y: h.y, r: h.r - HALO + RING }).collect();
    let kiss = |a: &Round, b: &Round| {
        let t = a.r / (a.r + b.r);
        (hypot(a.x - b.x, a.y - b.y) < a.r + b.r + 16.0).then_some((a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))
    };
    let mut out = vec![];
    for (i, a) in balls.iter().enumerate() {
        for (j, b) in balls.iter().enumerate().skip(i + 1) {
            for c in &balls[j + 1..] {
                if let (Some(p), Some(q), Some(r)) = (kiss(a, b), kiss(b, c), kiss(a, c)) {
                    let (x, y) = (round((p.0 + q.0 + r.0) / 3.0), round((p.1 + q.1 + r.1) / 3.0));
                    out.push(Halo { id: format!("fill:{group}{}", out.len()), group: group.into(), ball: String::new(), x, y, r: 20.0 });
                }
            }
        }
    }
    out
}

impl Plan {
    /// Section gần điểm này nhất, và còn cách nó bao xa (âm là đang ở trong). `but` là bong bóng đang được kéo.
    pub fn nearest(&self, (x, y): Xy, but: &str) -> Option<(&str, f64)> {
        let beds = self.halos.iter().filter(|h| h.ball != but || but.is_empty()).map(|h| (h.group.as_str(), hypot(x - h.x, y - h.y) - h.r));
        let pills = self.pills.iter().map(|(id, r)| (id.as_str(), reach(&Shape::rect(r), (x, y)) - 10.0));
        beds.chain(pills).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Section mà khung này đứng sát, nên kéo section thì nó đi theo.
    pub fn beside(&self, r: &Rect) -> Option<&str> {
        let me = Shape::rect(r);
        let beds = self.halos.iter().map(|h| (h.group.as_str(), gap(&Shape::ball(h.x, h.y, h.r), &me)));
        let pills = self.pills.iter().map(|(id, p)| (id.as_str(), gap(&Shape::rect(p), &me)));
        beds.chain(pills).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, d)| *d < 24.0).map(|(id, _)| id)
    }

    fn blocks(&self) -> Vec<Shape> {
        let beds = self.halos.iter().map(|h| Shape::ball(h.x, h.y, h.r));
        beds.chain(self.pills.values().chain(self.items.values()).map(Shape::rect)).collect()
    }

    /// Chỗ trống gần khung này nhất.
    pub fn free(&self, r: Rect) -> Rect {
        let q = seek(Shape::rect(&r), &self.blocks(), 14.0, self.size);
        Rect { x: round(q.x), y: round(q.y), ..r }
    }

    /// Khung này dời đi `by` thì dời được bao xa mà vẫn nằm trong mặt canvas.
    pub fn stay(&self, r: &Rect, by: Xy) -> Xy {
        let q = inside(Shape::block(r.x + by.0, r.y + by.1, r.w, r.h), self.size);
        (q.x - r.x, q.y - r.y)
    }

    /// Chỗ của dải màu khi sửa ghi chú này: giữa phía trên tờ giấy, trên hết chỗ thì xuống dưới. Không ra khỏi mặt canvas.
    pub fn paints(&self, note: &Rect) -> Rect {
        let (w, h, gap) = PAINTS;
        let bar = Rect { x: note.cx() - w / 2.0, y: note.y - gap - h, w, h };
        let (dx, dy) = self.stay(&bar, (0.0, 0.0));
        Rect { x: bar.x + dx, y: if dy > 0.0 { note.b() + gap } else { bar.y }, ..bar }
    }

    pub fn ball(&self, id: &str) -> Option<Rect> {
        self.at.get(id).map(|p| Rect { x: p.x - p.r, y: p.y - p.r, w: 2.0 * p.r, h: 2.0 * p.r })
    }

    /// Khung quanh cả section.
    pub fn group(&self, id: &str) -> Option<Rect> {
        let balls = self.halos.iter().filter(|h| h.group == id).filter_map(|h| self.ball(&h.ball));
        bound(balls.chain(self.pills.get(id).copied()))
    }

    /// Khung quanh mọi thứ đang có.
    pub fn bounds(&self) -> Option<Rect> {
        let beds = self.halos.iter().map(|h| Rect { x: h.x - h.r, y: h.y - h.r, w: 2.0 * h.r, h: 2.0 * h.r });
        bound(beds.chain(self.pills.values().copied()).chain(self.items.values().copied()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(id: &str, flip: bool, counts: &[f64]) -> Cluster {
        let list = counts.iter().enumerate().map(|(i, n)| Ball { id: format!("{id}{i}"), n: *n, min: 47.0, at: None }).collect();
        Cluster { id: id.into(), flip, pill: 120.0, list, at: None }
    }

    fn ask() -> Ask {
        let groups = vec![group("a", false, &[23.0, 12.0, 9.0, 6.0]), group("b", true, &[18.0, 4.0]), group("c", false, &[21.0, 14.0, 10.0, 5.0])];
        let note = Item { id: "n".into(), w: 178.0, h: 100.0, near: Some("a".into()), left: true, at: None, hint: None };
        let photo = Item { id: "p".into(), w: 168.0, h: 166.0, near: Some("b".into()), left: false, at: None, hint: None };
        Ask { days: 30.0, groups, items: vec![note, photo], ..Ask::default() }
    }

    fn plan(a: &Ask) -> Plan {
        a.plan(&mut Looks::new(), "month0")
    }

    /// Lưu lại chỗ đang đứng, như lần đầu người dùng kéo một thứ.
    fn seated(mut a: Ask) -> Ask {
        let p = plan(&a);
        for g in &mut a.groups {
            let (x, y) = (p.pills[&g.id].cx(), p.pills[&g.id].cy());
            g.list.iter_mut().for_each(|b| b.at = Some((p.at[&b.id].x - x, p.at[&b.id].y - y)));
            g.at = Some((x, y));
        }
        a.items.iter_mut().for_each(|i| i.at = Some((p.items[&i.id].x, p.items[&i.id].y)));
        a
    }

    /// Bong bóng cách nhau, cách tên section, và cách nhau tính cả vòng.
    fn apart(p: &Plan) {
        let all: Vec<_> = p.at.iter().collect();
        for (i, (one, a)) in all.iter().enumerate() {
            for (two, b) in &all[i + 1..] {
                assert!(hypot(a.x - b.x, a.y - b.y) >= a.r + b.r, "{one} đè {two}");
            }
            for (name, r) in &p.pills {
                assert!(reach(&Shape::rect(r), (a.x, a.y)) >= a.r, "{one} đè tên {name}");
            }
        }
    }

    fn all_inside(p: &Plan) {
        let whole = sheet(p.size);
        let balls = p.at.keys().filter_map(|id| p.ball(id));
        for r in balls.chain(p.pills.values().copied()).chain(p.items.values().copied()) {
            assert!(whole.holds(&r), "{r:?} ra ngoài {whole:?}");
        }
    }

    #[test]
    fn an_untouched_canvas_keeps_the_drawn_layout_in_its_middle() {
        for wide in [0.0, 412.0] {
            let p = plan(&Ask { wide, ..ask() });
            assert!(!p.placed);
            assert_eq!((p.at.len(), p.pills.len(), p.items.len()), (10, 3, 2));
            apart(&p);
            all_inside(&p);
            let r = p.bounds().unwrap();
            assert!((r.cx() - p.size.0 / 2.0).abs() < 120.0 && (r.cy() - p.size.1 / 2.0).abs() < 120.0, "{r:?}");
        }
    }

    #[test]
    fn more_days_make_a_bigger_bubble() {
        let p = plan(&ask());
        assert!(p.at["a0"].r > p.at["a1"].r && p.at["a1"].r > p.at["a3"].r);
    }

    #[test]
    fn bubbles_rank_by_days_across_sections() {
        for wide in [0.0, 412.0] {
            let p = plan(&Ask { wide, items: vec![], ..ask() });
            let r = |id: &str| p.at[id].r;
            assert!(r("a0") > r("c0") && r("c0") > r("b0") && r("b0") > r("a1") && r("a1") > r("b1"), "{:?}", p.at);
        }
    }

    #[test]
    fn a_lone_bubble_still_has_room_to_grow() {
        let r = |n: f64| plan(&Ask { groups: vec![group("a", false, &[n])], items: vec![], ..ask() }).at["a0"].r;
        let sizes = [1.0, 10.0, 20.0, 30.0].map(r);
        assert!(sizes.windows(2).all(|x| x[0] + 10.0 < x[1]), "{sizes:?}");
    }

    #[test]
    fn a_phone_stacks_sections_down_the_page() {
        let mut looks = Looks::new();
        let p = Ask { wide: 412.0, ..ask() }.plan(&mut looks, "month0");
        assert!(p.pills["a"].y < p.pills["b"].y && p.pills["b"].y < p.pills["c"].y);
        assert!(p.bounds().unwrap().w <= 412.0);
        assert_eq!(looks.len(), 3);
    }

    #[test]
    fn one_more_press_keeps_a_phone_cluster_in_shape() {
        let mut looks = Looks::new();
        let mut a = Ask { wide: 412.0, ..ask() };
        a.plan(&mut looks, "month0");
        let before = looks.clone();
        a.groups[0].list[0].n += 1.0;
        a.plan(&mut looks, "month0");
        assert_eq!(looks, before);
    }

    #[test]
    fn saving_every_place_moves_nothing() {
        for wide in [0.0, 412.0] {
            let a = Ask { wide, ..ask() };
            let (before, after) = (plan(&a), plan(&seated(a)));
            assert!(after.placed);
            assert_eq!((&before.pills, &before.items), (&after.pills, &after.items));
            assert_eq!(before.at, after.at);
        }
    }

    #[test]
    fn habits_follow_their_section_and_others_stay() {
        let a = seated(ask());
        let mut b = a.clone();
        b.groups[2].at = a.groups[2].at.map(|(x, y)| (x + 400.0, y + 300.0));
        let (before, after) = (plan(&a), plan(&b));
        for (id, p) in &before.at {
            let q = after.at[id];
            let by = if id.starts_with('c') { (400.0, 300.0) } else { (0.0, 0.0) };
            assert_eq!((q.x - p.x, q.y - p.y), by, "{id}");
        }
    }

    #[test]
    fn things_without_a_place_find_a_free_one_and_always_the_same() {
        let mut a = seated(ask());
        a.groups[0].list.push(Ball { id: "new".into(), n: 3.0, min: 55.0, at: None });
        a.groups.push(group("d", true, &[4.0, 2.0]));
        a.items.push(Item { id: "m".into(), w: 178.0, h: 110.0, near: Some("a".into()), left: true, at: None, hint: None });
        a.items.push(Item { id: "q".into(), w: 220.0, h: 200.0, near: None, left: false, at: None, hint: None });
        let (before, p) = (plan(&seated(ask())), plan(&a));
        assert!(before.at.iter().all(|(id, at)| p.at[id] == *at), "thứ đã có chỗ phải đứng yên");
        apart(&p);
        all_inside(&p);
        let shapes: Vec<Rect> = p.items.values().copied().collect();
        for (i, r) in shapes.iter().enumerate() {
            assert!(shapes[i + 1..].iter().all(|q| !q.touches(r)), "{r:?}");
            assert!(p.at.values().all(|b| reach(&Shape::rect(r), (b.x, b.y)) >= b.r));
        }
        let near = hypot(p.at["new"].x - p.pills["a"].cx(), p.at["new"].y - p.pills["a"].cy());
        assert!(near < 420.0, "habit mới cách section {near}");
        // Máy khác có thể liệt kê bong bóng theo thứ tự khác.
        a.groups.iter_mut().for_each(|g| g.list.reverse());
        assert_eq!(plan(&a).at, p.at);
    }

    #[test]
    fn a_growing_bubble_pushes_only_smaller_ones() {
        let mut a = seated(ask());
        a.groups[0].list[1].n = 60.0;
        let p = plan(&a);
        apart(&p);
        let g = &a.groups[0];
        let home = |i: usize| {
            let (at, by) = (g.at.unwrap(), g.list[i].at.unwrap());
            (at.0 + by.0, at.1 + by.1)
        };
        assert_eq!((p.at["a1"].x, p.at["a1"].y), home(1));
    }

    #[test]
    fn nothing_leaves_the_sheet() {
        let mut a = seated(ask());
        a.groups[0].at = Some((-9000.0, 40.0));
        a.groups[1].at = Some((12000.0, 40.0));
        a.items[0].at = Some((9590.0, -5000.0));
        let p = plan(&a);
        apart(&p);
        all_inside(&p);
        let far = Rect { x: 100.0, y: 100.0, w: 80.0, h: 80.0 };
        assert_eq!(p.stay(&far, (-9000.0, 30.0)), (EDGE - AROUND.0 - 100.0, 30.0));
        // Đặt ra quanh phần giữa thì đứng yên ở đó.
        for at in [(-500.0, -700.0), (4000.0, 2900.0)] {
            a.items[0].at = Some(at);
            let p = plan(&a);
            assert_eq!((p.items["n"].x, p.items["n"].y), at);
            all_inside(&p);
        }
    }

    #[test]
    fn the_colors_of_a_note_stay_beside_it_and_on_the_sheet() {
        let p = plan(&ask());
        let all = sheet(p.size);
        let note = Rect { x: 900.0, y: 900.0, w: 178.0, h: 110.0 };
        let bar = p.paints(&note);
        assert_eq!(bar.cx(), note.cx());
        assert!(bar.b() < note.y);
        // Sát góc trên của mặt canvas: xuống dưới tờ giấy và lệch vào trong.
        for x in [all.x + EDGE, all.r() - EDGE - note.w] {
            let note = Rect { x, y: all.y + EDGE, ..note };
            let bar = p.paints(&note);
            assert!(bar.y > note.b());
            assert!(all.holds(&bar));
        }
    }

    #[test]
    fn the_ghost_stands_where_it_was_dropped() {
        let free = Ghost { group: "b".into(), min: 47.0, at: (700.0, 700.0) };
        let p = plan(&Ask { ghost: Some(free), ..ask() });
        assert!(!p.placed);
        assert_eq!((p.at[GHOST].x, p.at[GHOST].y), (700.0, 700.0));
        let on = p.at["a0"];
        let p = plan(&Ask { ghost: Some(Ghost { group: "a".into(), min: 47.0, at: (on.x, on.y) }), ..ask() });
        apart(&p);
    }

    #[test]
    fn a_point_belongs_to_the_closest_section() {
        let p = plan(&ask());
        let b = p.at["b0"];
        let (who, d) = p.nearest((b.x, b.y), "").unwrap();
        assert_eq!(who, "b");
        assert!(d < 0.0);
        let edge = Rect { x: b.x + b.r + 30.0, y: b.y, w: 60.0, h: 60.0 };
        assert_eq!(p.beside(&edge), Some("b"));
        assert_eq!(p.beside(&Rect { x: 40.0, y: 40.0, ..edge }), None);
        assert!(Plan::default().nearest((0.0, 0.0), "").is_none());
    }

    #[test]
    fn a_free_spot_touches_nothing() {
        let p = plan(&ask());
        let b = p.at["b0"];
        let r = p.free(Rect { x: b.x, y: b.y, w: 178.0, h: 110.0 });
        assert!(p.beside(&r).is_none_or(|_| p.at.values().all(|b| reach(&Shape::rect(&r), (b.x, b.y)) >= b.r + HALO)));
        assert!(p.items.values().all(|i| !i.touches(&r)));
    }
}
