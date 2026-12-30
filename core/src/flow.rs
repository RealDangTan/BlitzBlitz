//! Sơ đồ mà Zét, hay một hệ thống ngoài, vẽ lên Board. Người vẽ chỉ nói có những bước nào và bước nào dẫn tới bước nào;
//! từng ô đứng ở đâu thì tính ở đây.
//!
//! Các bước xếp thành từng hàng theo thứ tự đi, trong mỗi hàng thì đổi chỗ cho ít đường cắt nhau, rồi mỗi ô được kéo về
//! gần những ô nối với nó. Đường đi giữa hai ô do màn Board vẽ, nên người dùng kéo ô đi đâu thì mũi tên theo tới đó.

use crate::data::Data;
use crate::model::*;
use crate::shape;
use crate::time::Millis;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flow {
    pub name: String,
    /// Đi từ trái sang phải. Không thì đi từ trên xuống.
    pub across: bool,
    pub steps: Vec<Step>,
    pub links: Vec<Way>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    /// Tên ngắn để [`Way`] gọi tới, chỉ có nghĩa trong sơ đồ này.
    pub key: String,
    pub text: String,
    /// `round`, `rect`, `oval` hoặc `diamond`. Chữ khác thì là `round`.
    pub shape: String,
    /// Tên một [`Hue`]. Chữ khác thì không tô màu.
    pub hue: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Way {
    pub from: String,
    pub to: String,
    pub label: String,
}

/// Nhiều hơn thế thì không còn là sơ đồ đơn giản, và một lần vẽ sai sẽ phủ kín board.
pub const STEPS: usize = 60;
const LINKS: usize = 120;
/// Khoảng trống quanh sơ đồ trong khung của nó: trên có tên khung, bên phải và dưới có đường quay lại vòng ra ngoài.
const PAD: f64 = 36.0;
const HEAD: f64 = 58.0;
const LOOP: f64 = 28.0;
/// Chữ cạnh mũi tên.
const LABEL: f64 = 16.0;
/// Mực của chữ cạnh mũi tên, cùng màu với mũi tên chưa chọn màu.
const LABEL_INK: &str = "#4b5178";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Area {
    fn cx(&self) -> f64 {
        self.x + self.w / 2.0
    }

    fn cy(&self) -> f64 {
        self.y + self.h / 2.0
    }

    pub fn r(&self) -> f64 {
        self.x + self.w
    }

    pub fn b(&self) -> f64 {
        self.y + self.h
    }

    /// Hai ô đè lên nhau. Chạm mép thì chưa phải.
    pub fn hits(&self, o: &Area) -> bool {
        self.x < o.r() && o.x < self.r() && self.y < o.b() && o.y < self.b()
    }
}

/// Một đường đã biết nối ô nào với ô nào.
#[derive(Clone, Debug)]
struct Link {
    from: usize,
    to: usize,
    label: String,
    /// Quay về một bước trước đó.
    back: bool,
}

impl Flow {
    /// Không có bước nào vẽ được.
    pub fn is_empty(&self) -> bool {
        self.kept().is_empty()
    }

    fn kept(&self) -> Vec<&Step> {
        self.steps.iter().filter(|s| !s.text.trim().is_empty()).take(STEPS).collect()
    }

    /// Mọi món của sơ đồ, dưới trước trên sau: khung, các ô, mũi tên, rồi chữ cạnh mũi tên. `at` là góc trên trái của khung.
    pub fn items(&self, board: &str, now: Millis, at: Spot, z: f64, mut id: impl FnMut() -> Id) -> Vec<BoardItem> {
        let steps = self.kept();
        if steps.is_empty() {
            return vec![];
        }
        let links = self.links(&steps);
        let boxes = lay(&steps, &links, self.across);
        let labels: Vec<(String, Area)> = links.iter().filter(|l| !l.label.is_empty()).map(|l| (l.label.clone(), beside(l, &boxes, self.across))).collect();

        let all = || boxes.iter().chain(labels.iter().map(|(_, a)| a));
        let (left, top) = (all().map(|a| a.x).fold(f64::MAX, f64::min), all().map(|a| a.y).fold(f64::MAX, f64::min));
        let (right, low) = (all().map(Area::r).fold(f64::MIN, f64::max), all().map(Area::b).fold(f64::MIN, f64::max));
        let loops = if links.iter().any(|l| l.back) { LOOP } else { 0.0 };
        let (dx, dy) = (at.x + PAD - left, at.y + HEAD - top);

        let mut out: Vec<BoardItem> = vec![];
        let mut add = |item: BoardItem| {
            let new = BoardItem { id: id(), created: Some(now), board: board.into(), z: z + out.len() as f64, ..item };
            out.push(new);
            out.last().map(|i| i.id.clone()).unwrap_or_default()
        };
        let frame = Some(add(BoardItem {
            kind: ItemKind::Frame,
            x: at.x,
            y: at.y,
            w: (right - left + PAD * 2.0 + if self.across { 0.0 } else { loops }).round(),
            h: (low - top + HEAD + PAD + if self.across { loops } else { 0.0 }).round(),
            text: short(&self.name, 80),
            hue: Some(Hue::Mint),
            ..BoardItem::default()
        }));
        let put = |a: &Area, item: BoardItem| BoardItem { x: (a.x + dx).round(), y: (a.y + dy).round(), w: a.w, h: a.h, frame: frame.clone(), ..item };
        let ids: Vec<Id> = steps
            .iter()
            .zip(&boxes)
            .map(|(s, a)| {
                add(put(a, BoardItem { kind: ItemKind::Shape, look: look(s).into(), hue: Hue::parse(&s.hue), text: words(s), ..BoardItem::default() }))
            })
            .collect();
        for l in &links {
            // Đường quay lại ra vào ở cùng một phía, để không đè lên đường đi tới.
            let side = l.back.then_some(if self.across { Spot { x: 0.5, y: 1.0 } } else { Spot { x: 1.0, y: 0.5 } });
            let (from, to) = (Some(ids[l.from].clone()), Some(ids[l.to].clone()));
            add(BoardItem { kind: ItemKind::Arrow, look: "elbow".into(), from, to, a: side, b: side, ..BoardItem::default() });
        }
        for (text, a) in &labels {
            add(put(a, BoardItem { kind: ItemKind::Text, text: text.clone(), size: LABEL, ink: LABEL_INK.into(), ..BoardItem::default() }));
        }
        out
    }

    /// Những đường nối có thật giữa các bước được vẽ. Trùng nhau, hoặc nối một ô với chính nó, thì bỏ.
    fn links(&self, steps: &[&Step]) -> Vec<Link> {
        let find = |key: &str| steps.iter().position(|s| !key.trim().is_empty() && s.key.trim() == key.trim());
        let mut out: Vec<Link> = vec![];
        for way in &self.links {
            let (Some(from), Some(to)) = (find(&way.from), find(&way.to)) else { continue };
            if from != to && !out.iter().any(|l| (l.from, l.to) == (from, to)) && out.len() < LINKS {
                out.push(Link { from, to, label: short(&way.label, 24), back: false });
            }
        }
        mark_backs(steps.len(), &mut out);
        out
    }
}

/// Một chỗ trong hàng: một ô, hoặc lối cho một đường đi qua hàng đó.
#[derive(Clone, Copy, Debug)]
struct Cell {
    wide: f64,
    /// Lối đi thì nặng hơn ô, nên ô nép sang bên chứ đường không bị đẩy cong.
    weight: f64,
}

/// Tìm các đường khép thành vòng, bắt đầu từ những bước không có gì dẫn tới.
fn mark_backs(n: usize, links: &mut [Link]) {
    fn visit(at: usize, links: &mut [Link], seen: &mut [u8]) {
        seen[at] = 1;
        for i in 0..links.len() {
            if links[i].from != at {
                continue;
            }
            match seen[links[i].to] {
                0 => visit(links[i].to, links, seen),
                1 => links[i].back = true,
                _ => {}
            }
        }
        seen[at] = 2;
    }
    let first: Vec<usize> = (0..n).filter(|i| !links.iter().any(|l| l.to == *i)).collect();
    let mut seen = vec![0; n];
    for at in first.into_iter().chain(0..n) {
        if seen[at] == 0 {
            visit(at, links, &mut seen);
        }
    }
}

/// Chỗ đứng của từng ô.
fn lay(steps: &[&Step], links: &[Link], across: bool) -> Vec<Area> {
    let n = steps.len();
    let sizes: Vec<(f64, f64)> = steps.iter().map(|s| size(s)).collect();
    let ahead: Vec<(usize, usize)> = links.iter().filter(|l| !l.back).map(|l| (l.from, l.to)).collect();
    let mut level = vec![0; n];
    for _ in 0..n {
        for &(a, b) in &ahead {
            level[b] = level[b].max(level[a] + 1);
        }
    }

    // Đường đi qua nhiều hàng thì giữ một lối hẹp ở mỗi hàng nó đi qua.
    let mut cells: Vec<Cell> = sizes.iter().map(|s| Cell { wide: if across { s.1 } else { s.0 }, weight: 1.0 }).collect();
    let mut rows: Vec<Vec<usize>> = vec![vec![]; level.iter().max().map_or(0, |m| m + 1)];
    for (i, l) in level.iter().enumerate() {
        rows[*l].push(i);
    }
    let mut ups: Vec<Vec<usize>> = vec![vec![]; n];
    let mut downs: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in &ahead {
        let mut last = a;
        for row in &mut rows[level[a] + 1..level[b]] {
            let new = cells.len();
            cells.push(Cell { wide: 24.0, weight: 4.0 });
            row.push(new);
            ups.push(vec![last]);
            downs.push(vec![]);
            downs[last].push(new);
            last = new;
        }
        downs[last].push(b);
        ups[b].push(last);
    }

    let mut seat = vec![0.0; cells.len()];
    // Chỗ đứng giữa những ô nối với nó. Không nối với ô nào thì ở yên.
    let mean = |near: &[usize], seat: &[f64], own: usize| {
        let all: f64 = near.iter().map(|i| cells[*i].weight).sum();
        if near.is_empty() { seat[own] } else { near.iter().map(|i| seat[*i] * cells[*i].weight).sum::<f64>() / all }
    };
    let number = |row: &[usize], seat: &mut [f64]| row.iter().enumerate().for_each(|(i, c)| seat[*c] = i as f64);
    rows.iter().for_each(|row| number(row, &mut seat));
    for _ in 0..4 {
        for down in [true, false] {
            let near = if down { &ups } else { &downs };
            for i in 0..rows.len() {
                let at = if down { i } else { rows.len() - 1 - i };
                let mut keys: Vec<(usize, f64)> = rows[at].iter().map(|c| (*c, mean(&near[*c], &seat, *c))).collect();
                keys.sort_by(|a, b| a.1.total_cmp(&b.1));
                rows[at] = keys.into_iter().map(|k| k.0).collect();
                number(&rows[at], &mut seat);
            }
        }
    }

    let gap = if across { 36.0 } else { 48.0 };
    for row in &rows {
        let start: Vec<f64> = vec![0.0; row.len()];
        spread(row, &start, &cells, gap).into_iter().zip(row).for_each(|(x, c)| seat[*c] = x);
    }
    for _ in 0..4 {
        for down in [true, false] {
            let near = if down { &ups } else { &downs };
            for i in 0..rows.len() {
                let row = &rows[if down { i } else { rows.len() - 1 - i }];
                let want: Vec<f64> = row.iter().map(|c| mean(&near[*c], &seat, *c)).collect();
                spread(row, &want, &cells, gap).into_iter().zip(row).for_each(|(x, c)| seat[*c] = x);
            }
        }
    }

    let label = links.iter().map(|l| label_wide(&l.label)).fold(0.0, f64::max);
    let step = match (across, label > 0.0) {
        (true, true) => (label * 2.0 + 44.0).clamp(120.0, 300.0),
        (true, false) => 90.0,
        (false, true) => 92.0,
        (false, false) => 72.0,
    };
    let tall = |i: usize| if across { sizes[i].0 } else { sizes[i].1 };
    let mut out = vec![Area::default(); n];
    let mut from = 0.0;
    for row in &rows {
        let most = row.iter().filter(|c| **c < n).map(|c| tall(*c)).fold(0.0, f64::max);
        for &c in row.iter().filter(|c| **c < n) {
            let ((w, h), mid) = (sizes[c], from + most / 2.0);
            let (cx, cy) = if across { (mid, seat[c]) } else { (seat[c], mid) };
            out[c] = Area { x: cx - w / 2.0, y: cy - h / 2.0, w, h };
        }
        from += most + step;
    }
    out
}

/// Đặt một hàng gần nhất với chỗ mong muốn mà không ô nào đè ô nào, giữ nguyên thứ tự. Đây là hồi quy đơn điệu: ô nào
/// muốn đứng trước ô bên trái nó thì cả hai gộp thành một khối và đứng ở giữa hai chỗ mong muốn.
fn spread(row: &[usize], want: &[f64], cells: &[Cell], gap: f64) -> Vec<f64> {
    let mut offs = vec![0.0; row.len()];
    for i in 1..row.len() {
        offs[i] = offs[i - 1] + (cells[row[i - 1]].wide + cells[row[i]].wide) / 2.0 + gap;
    }
    // Mỗi khối: tổng chỗ mong muốn nhân sức nặng, tổng sức nặng, và số ô.
    let mut blocks: Vec<(f64, f64, usize)> = vec![];
    for (i, c) in row.iter().enumerate() {
        let weight = cells[*c].weight;
        let mut new = ((want[i] - offs[i]) * weight, weight, 1);
        while let Some(&(sum, all, n)) = blocks.last()
            && sum / all > new.0 / new.1
        {
            blocks.pop();
            new = (new.0 + sum, new.1 + all, new.2 + n);
        }
        blocks.push(new);
    }
    let seats = blocks.iter().flat_map(|(sum, all, n)| std::iter::repeat_n(sum / all, *n));
    seats.zip(&offs).map(|(x, o)| x + o).collect()
}

/// Chữ cạnh một mũi tên đứng gần đầu nhọn, nơi các đường đã tách nhau ra. Cách chọn phía theo đúng cách màn Board vẽ mũi
/// tên tự do: hai ô cách nhau theo chiều nào nhiều hơn thì đường đi theo chiều đó.
fn beside(l: &Link, boxes: &[Area], across: bool) -> Area {
    let (a, b, w, h) = (boxes[l.from], boxes[l.to], label_wide(&l.label), 20.0);
    let hold = |v: f64, lo: f64, hi: f64| if hi - lo < 24.0 { (lo + hi) / 2.0 } else { v.min(hi - 12.0).max(lo + 12.0) };
    let (x, y) = match (l.back, across) {
        (true, true) => ((a.cx() + b.cx() - w) / 2.0, a.b().max(b.b()) + 24.0),
        (true, false) => (a.r().max(b.r()) + 27.0, (a.cy() + b.cy() - h) / 2.0),
        (false, _) if (b.x - a.r()).max(a.x - b.r()) >= (b.y - a.b()).max(a.y - b.b()) => {
            (if b.x >= a.r() { b.x - w - 16.0 } else { b.r() + 16.0 }, hold(a.cy(), b.y, b.b()) - 24.0)
        }
        (false, _) => (hold(a.cx(), b.x, b.r()) + 8.0, if b.y >= a.b() { b.y - 38.0 } else { b.b() + 18.0 }),
    };
    Area { x, y, w, h }
}

fn label_wide(label: &str) -> f64 {
    if label.is_empty() { 0.0 } else { (label.chars().count() as f64 * LABEL * 0.58 + 6.0).ceil() }
}

fn look(s: &Step) -> &'static str {
    ["round", "rect", "oval", "diamond"].into_iter().find(|l| *l == s.shape).unwrap_or("round")
}

fn words(s: &Step) -> String {
    short(&s.text, 140)
}

/// Cỡ ô vừa với chữ của nó. Chữ trên ô đậm cỡ 17, mỗi dòng cao 20,4; hình thoi thì chữ chỉ có chỗ ở giữa.
fn size(s: &Step) -> (f64, f64) {
    const LETTER: f64 = 9.4;
    let text = words(s);
    let long = text.chars().count() as f64 * LETTER;
    let word = text.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(0) as f64 * LETTER;
    let (side, least, most, low) = match look(s) {
        "diamond" => (76.0, 180.0, 260.0, 120.0),
        "oval" => (54.0, 150.0, 240.0, 84.0),
        _ => (26.0, 150.0, 240.0, 64.0),
    };
    let w = (long.min(most - side).max(word) + side).clamp(least, most.max(word + side)).ceil();
    // Chữ xuống dòng theo từng từ, nên mỗi dòng thường hụt vài chữ cái.
    let tall = |room: f64| (long / room * 1.12).ceil().max(1.0) * 20.4;
    let h = match look(s) {
        narrow @ ("diamond" | "oval") => shape::tall_for(narrow, w, low, tall),
        _ => (tall(w - side) + 28.0).max(low),
    };
    (w, h.ceil())
}

pub(crate) fn short(text: &str, most: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= most { text } else { text.chars().take(most - 1).chain(['…']).collect() }
}

/// Chỗ trống cho một sơ đồ mới: bên phải mọi thứ đang có trên board, ngang với món cao nhất. Kèm lớp nằm trên cùng.
pub(crate) fn room(data: &Data, board: &str) -> (Spot, f64) {
    let items = data.items_of(board);
    let mut seen: Vec<Spot> = vec![];
    for i in &items {
        // Cỡ của món không ghi cỡ, giống `Thing::size` ở màn Board.
        let wide = match i.kind {
            ItemKind::Task if i.hue.is_none() => 316.0,
            _ if i.w > 0.0 => i.w,
            _ => 150.0,
        };
        match i.kind {
            // Đầu mũi tên đã bám vào món khác thì đi theo món đó.
            ItemKind::Arrow => seen.extend([i.a.filter(|_| i.from.is_none()), i.b.filter(|_| i.to.is_none())].into_iter().flatten()),
            _ => seen.push(Spot { x: i.x + wide, y: i.y }),
        }
    }
    let z = items.last().map_or(0.0, |i| i.z + 1.0);
    let at = match seen.is_empty() {
        true => Spot { x: 72.0, y: 96.0 },
        false => Spot {
            x: (seen.iter().map(|p| p.x).fold(f64::MIN, f64::max) + 90.0).round(),
            y: seen.iter().map(|p| p.y).fold(f64::MAX, f64::min).round(),
        },
    };
    (at, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mỗi bước viết `tên`, hình thoi viết `tên?`. Mỗi đường viết `a>b` hoặc `a>b:chữ`.
    fn flow(steps: &str, links: &str) -> Flow {
        let step = |s: &str| {
            let key = s.trim_end_matches('?').to_owned();
            Step { text: format!("Bước {key}"), shape: if s.ends_with('?') { "diamond" } else { "round" }.into(), key, hue: String::new() }
        };
        let way = |s: &str| {
            let (from, rest) = s.split_once('>').unwrap();
            let (to, label) = rest.split_once(':').unwrap_or((rest, ""));
            Way { from: from.into(), to: to.into(), label: label.into() }
        };
        Flow { name: "Đăng nhập".into(), across: false, steps: steps.split(' ').map(step).collect(), links: links.split(' ').filter(|s| !s.is_empty()).map(way).collect() }
    }

    fn drawn(f: &Flow) -> Vec<BoardItem> {
        let mut n = 0;
        f.items("b", 5, Spot { x: 100.0, y: 50.0 }, 3.0, || {
            n += 1;
            format!("i{n}")
        })
    }

    fn boxes(all: &[BoardItem]) -> Vec<Area> {
        all.iter().filter(|i| i.kind == ItemKind::Shape).map(|i| Area { x: i.x, y: i.y, w: i.w, h: i.h }).collect()
    }

    fn apart(all: &[BoardItem]) {
        let boxes = boxes(all);
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                assert!(a.r() <= b.x || b.r() <= a.x || a.b() <= b.y || b.b() <= a.y, "{a:?} đè {b:?}");
            }
        }
        // Mọi ô và mọi chữ nằm trọn trong khung.
        let f = &all[0];
        for i in all.iter().filter(|i| matches!(i.kind, ItemKind::Shape | ItemKind::Text)) {
            assert!(i.x > f.x && i.y > f.y && i.x + i.w < f.x + f.w && i.y + i.h < f.y + f.h, "{i:?}");
            assert_eq!(i.frame.as_deref(), Some("i1"));
        }
    }

    #[test]
    fn a_straight_flow_is_a_straight_line() {
        let all = drawn(&flow("a b c", "a>b b>c"));
        assert_eq!(all.len(), 1 + 3 + 2);
        apart(&all);
        let b = boxes(&all);
        assert!(b[0].b() < b[1].y && b[1].b() < b[2].y);
        assert_eq!((b[0].cx(), b[1].cx()), (b[1].cx(), b[2].cx()));
        assert_eq!((all[0].x, all[0].y, all[0].text.as_str()), (100.0, 50.0, "Đăng nhập"));
        assert!(all.iter().enumerate().all(|(n, i)| i.z == 3.0 + n as f64 && i.board == "b" && i.created == Some(5)));

        let b = boxes(&drawn(&Flow { across: true, ..flow("a b c", "a>b b>c") }));
        assert!(b[0].r() < b[1].x && b[1].r() < b[2].x);
        assert_eq!(b[0].cy(), b[2].cy());
    }

    #[test]
    fn a_choice_splits_evenly_and_a_way_back_goes_round_the_side() {
        let f = flow("mo nhap dung? nha quen", "mo>nhap nhap>dung dung>nha:Đúng dung>quen:Sai quen>nhap");
        for across in [false, true] {
            let all = drawn(&Flow { across, ..f.clone() });
            apart(&all);
            let arrows: Vec<&BoardItem> = all.iter().filter(|i| i.kind == ItemKind::Arrow).collect();
            let backs: Vec<&&BoardItem> = arrows.iter().filter(|i| i.a.is_some()).collect();
            assert_eq!((arrows.len(), backs.len()), (5, 1));
            assert_eq!((backs[0].from.as_deref(), backs[0].to.as_deref()), (Some("i6"), Some("i3")));
            assert_eq!(all.iter().filter(|i| i.kind == ItemKind::Text).map(|i| i.text.as_str()).collect::<Vec<_>>(), ["Đúng", "Sai"]);
        }
        let b = boxes(&drawn(&f));
        assert!((b[2].cx() - (b[3].cx() + b[4].cx()) / 2.0).abs() < 1.5);
        assert_eq!(b[3].cy(), b[4].cy());
    }

    #[test]
    fn a_long_way_does_not_run_through_the_boxes_between() {
        let b = boxes(&drawn(&flow("a b c", "a>b b>c a>c")));
        // Đường a>c đi thẳng xuống từ giữa ô a, nên ô b phải nép sang bên.
        assert!(b[1].x > b[0].cx() || b[1].r() < b[0].cx(), "{b:?}");
    }

    #[test]
    fn odd_input_still_gives_a_clean_drawing() {
        let mut f = flow("a b", "a>b a>b a>a a>khong :>b");
        f.steps.push(Step { text: "  ".into(), ..Step::default() });
        f.steps.push(Step { text: "Một mình ".repeat(60), shape: "ngôi sao".into(), hue: "tím".into(), ..Step::default() });
        let all = drawn(&f);
        apart(&all);
        assert_eq!(all.iter().filter(|i| i.kind == ItemKind::Arrow).count(), 1);
        let last = all.iter().rfind(|i| i.kind == ItemKind::Shape).unwrap();
        assert_eq!((last.look.as_str(), last.hue, last.text.chars().count()), ("round", None, 140));

        assert!(Flow::default().is_empty() && drawn(&Flow::default()).is_empty());
        let ring = drawn(&flow("a b c", "a>b b>c c>a"));
        apart(&ring);
        assert_eq!(ring.iter().filter(|i| i.a.is_some()).count(), 1);
        let many = Flow { steps: (0..200).map(|n| Step { key: n.to_string(), text: "x".into(), ..Step::default() }).collect(), ..Flow::default() };
        assert_eq!(boxes(&drawn(&many)).len(), STEPS);
    }

    #[test]
    fn boxes_grow_with_their_words() {
        let one = |text: &str, shape: &str| size(&Step { text: text.into(), shape: shape.into(), ..Step::default() });
        assert_eq!(one("Mở app", "round"), (150.0, 64.0));
        assert_eq!(one("Đúng?", "diamond"), (180.0, 120.0));
        let long = one("Kiểm tra mật khẩu người dùng vừa nhập có đúng không", "round");
        assert!(long.0 <= 240.0 && long.1 > 64.0, "{long:?}");
    }
}
