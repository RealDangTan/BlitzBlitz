//! Cả một board mà hệ thống ngoài dựng lên: ghi chú, chữ, hình, khung và mũi tên. Khác [`crate::flow`], ở đây bên kia tự
//! chọn chỗ đứng cho từng món. Bên đó không đo được chữ, nên app nới món cho vừa chữ, nới khung cho ôm hết món bên trong,
//! rồi đẩy xuống món nào bị món phía trên đè.

use crate::flow::{Area, short};
use crate::model::*;
use crate::shape;
use crate::time::Millis;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// Tên board, khi phải tạo board mới.
    pub name: String,
    pub items: Vec<Piece>,
    #[serde(default)]
    pub arrows: Vec<Tie>,
}

/// Một món. `x`, `y` là góc trên trái, chỉ cần đúng so với nhau: cả hình được dời vào chỗ trống của board.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    /// Tên ngắn để [`Tie`] gọi tới, chỉ có nghĩa trong lần vẽ này.
    #[serde(default)]
    pub key: String,
    pub kind: PieceKind,
    #[serde(default)]
    pub text: String,
    pub x: f64,
    pub y: f64,
    /// 0 là cỡ có sẵn.
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub h: f64,
    #[serde(default)]
    pub hue: Option<Hue>,
    /// Một `look` trong [`shape::LIBRARY`], khi món là hình.
    #[serde(default)]
    pub shape: String,
    /// Cỡ chữ, khi món là chữ rời. 0 là cỡ có sẵn.
    #[serde(default)]
    pub size: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PieceKind {
    #[default]
    Note,
    Text,
    Shape,
    /// Món nào có góc trên trái nằm trong khung thì thuộc về khung.
    Frame,
}

/// Mũi tên giữa hai món. Chỉ nối được ghi chú và hình.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tie {
    pub from: String,
    pub to: String,
}

/// Nhiều hơn thế thì một lần vẽ sai sẽ phủ kín board.
pub const PIECES: usize = 200;
pub const TIES: usize = 200;
/// Xa hơn thế thì không ai tìm ra món đó nữa.
const FAR: f64 = 20_000.0;
/// Khoảng hở giữa hai món khi phải đẩy một món xuống.
const GAP: f64 = 16.0;
/// Lề trong của khung. Trên đầu rộng hơn vì có nhãn tên khung, và nhãn nhô khỏi mép trên một đoạn.
const PAD: f64 = 24.0;
const HEAD: f64 = 38.0;
const TAB: f64 = 22.0;

impl Piece {
    /// Nối mũi tên vào được.
    pub fn takes_arrows(&self) -> bool {
        matches!(self.kind, PieceKind::Note | PieceKind::Shape)
    }

    /// Bản ghi của món, đã đủ chỗ cho chữ, còn chưa có chỗ đứng.
    fn item(&self) -> BoardItem {
        let sized = |v: f64, own: f64, least: f64| if v > 0.0 { v.clamp(least, 4000.0) } else { own };
        let text = |most: usize| self.text.trim().chars().take(most).collect::<String>();
        fit(match self.kind {
            PieceKind::Note => BoardItem {
                kind: ItemKind::Note,
                w: sized(self.w, 180.0, 100.0),
                h: sized(self.h, 76.0, 60.0),
                hue: self.hue.or(Some(Hue::Yellow)),
                text: text(4000),
                ..BoardItem::default()
            },
            PieceKind::Text => BoardItem {
                kind: ItemKind::Text,
                w: sized(self.w, 0.0, 60.0),
                size: sized(self.size, 18.0, 12.0).min(96.0),
                fixed: self.w > 0.0,
                text: text(4000),
                ..BoardItem::default()
            },
            PieceKind::Shape => BoardItem {
                kind: ItemKind::Shape,
                w: sized(self.w, 170.0, 40.0),
                h: sized(self.h, 64.0, 40.0),
                hue: self.hue,
                look: shape::known(&self.shape).into(),
                text: text(400),
                ..BoardItem::default()
            },
            PieceKind::Frame => BoardItem {
                kind: ItemKind::Frame,
                w: sized(self.w, 320.0, 200.0),
                h: sized(self.h, 240.0, 140.0),
                hue: self.hue.or(Some(Hue::Mint)),
                text: short(&self.text, 80),
                ..BoardItem::default()
            },
        })
    }
}

impl Scene {
    /// Mọi món của board, dưới trước trên sau: khung, các món, rồi mũi tên. `at` là góc trên trái của cả hình.
    pub fn items(&self, board: &str, now: Millis, at: Spot, z: f64, mut id: impl FnMut() -> Id) -> Vec<BoardItem> {
        let pieces = &self.items[..self.items.len().min(PIECES)];
        let made: Vec<BoardItem> = pieces.iter().map(Piece::item).collect();
        let (areas, homes) = lay(pieces, &made);
        let (left, top) = (areas.iter().map(|a| a.x).fold(f64::MAX, f64::min), areas.iter().map(|a| a.y).fold(f64::MAX, f64::min));

        let ids: Vec<Id> = pieces.iter().map(|_| id()).collect();
        let place = |i: usize| {
            let (a, item) = (areas[i], made[i].clone());
            // Ghi chú tự dài theo chữ, nên chỉ khung mới nhận bề cao vừa tính.
            let h = if item.kind == ItemKind::Frame { a.h.round() } else { item.h };
            BoardItem { id: ids[i].clone(), x: (at.x + a.x - left).round(), y: (at.y + a.y - top).round(), w: a.w.round(), h, frame: homes[i].map(|f| ids[f].clone()), ..item }
        };
        let is_frame = |i: &usize| pieces[*i].kind == PieceKind::Frame;
        let frames = (0..pieces.len()).filter(is_frame).map(place);
        let rest = (0..pieces.len()).filter(|i| !is_frame(i)).map(place);
        let find = |key: &str| pieces.iter().position(|p| p.takes_arrows() && !key.trim().is_empty() && p.key.trim() == key.trim());
        let ends = self.arrows.iter().take(TIES).filter_map(|t| Some((find(&t.from)?, find(&t.to)?))).filter(|(from, to)| from != to);
        let ties: Vec<BoardItem> = ends
            .map(|(from, to)| BoardItem { id: id(), kind: ItemKind::Arrow, from: Some(ids[from].clone()), to: Some(ids[to].clone()), ..BoardItem::default() })
            .collect();
        let all = frames.chain(rest).chain(ties).enumerate();
        all.map(|(n, i)| BoardItem { created: Some(now), board: board.into(), z: z + n as f64, ..i }).collect()
    }
}

/// Chỗ đứng sau khi nới và đẩy, và khung chứa từng món.
fn lay(pieces: &[Piece], made: &[BoardItem]) -> (Vec<Area>, Vec<Option<usize>>) {
    let near = |v: f64| v.clamp(-FAR, FAR);
    let mut areas: Vec<Area> = pieces.iter().zip(made).map(|(p, i)| Area { x: near(p.x), y: near(p.y), w: i.w, h: tall(i) }).collect();
    let frames: Vec<usize> = (0..pieces.len()).filter(|i| pieces[*i].kind == PieceKind::Frame).collect();
    let holds = |f: &Area, a: &Area| (f.x..f.r()).contains(&a.x) && (f.y..f.b()).contains(&a.y);
    let homes: Vec<Option<usize>> =
        (0..pieces.len()).map(|i| frames.iter().rev().find(|f| !frames.contains(&i) && holds(&areas[**f], &areas[i])).copied()).collect();

    for &f in &frames {
        let kids: Vec<usize> = (0..pieces.len()).filter(|i| homes[*i] == Some(f)).collect();
        for (i, down) in kids.iter().zip(pushes(kids.iter().map(|i| areas[*i]).collect())) {
            areas[*i].y += down;
        }
        let own = areas[f];
        let (x, y) = kids.iter().fold((own.x, own.y), |(x, y), i| (x.min(areas[*i].x - PAD), y.min(areas[*i].y - HEAD)));
        let (r, b) = kids.iter().fold((own.r(), own.b()), |(r, b), i| (r.max(areas[*i].r() + PAD), b.max(areas[*i].b() + PAD)));
        areas[f] = Area { x, y, w: r - x, h: b - y };
    }

    // Khung đi cả khối cùng món bên trong.
    let whole: Vec<usize> = (0..pieces.len()).filter(|i| homes[*i].is_none()).collect();
    let block = |i: &usize| {
        let a = areas[*i];
        if frames.contains(i) { Area { y: a.y - TAB, h: a.h + TAB, ..a } } else { a }
    };
    for (i, down) in whole.iter().zip(pushes(whole.iter().map(block).collect())) {
        areas[*i].y += down;
        for (kid, home) in homes.iter().enumerate() {
            if *home == Some(*i) {
                areas[kid].y += down;
            }
        }
    }
    (areas, homes)
}

/// Mỗi món phải xuống bao nhiêu để không món nào đè món nào. Món ở trên đứng yên.
fn pushes(areas: Vec<Area>) -> Vec<f64> {
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by(|a, b| areas[*a].y.total_cmp(&areas[*b].y).then(areas[*a].x.total_cmp(&areas[*b].x)));
    let mut out = vec![0.0; areas.len()];
    let mut set: Vec<Area> = vec![];
    for i in order {
        let mut a = areas[i];
        while let Some(low) = set.iter().filter(|s| s.hits(&a)).map(Area::b).reduce(f64::max) {
            a.y = low + GAP;
        }
        out[i] = a.y - areas[i].y;
        set.push(a);
    }
    out
}

/// Bề cao của món trên board. Ghi chú không ghi bề cao theo chữ vì màn Board tự kéo dài nó, nên ở đây phải ước lượng.
fn tall(i: &BoardItem) -> f64 {
    match i.kind {
        // Chữ trên giấy cỡ 17, mỗi dòng cao 22,1, lề hai bên 28 và trên dưới 32. Chữ xuống dòng theo từng từ nên mỗi dòng
        // thường hụt vài chữ cái.
        ItemKind::Note => i.h.max((rows(&i.text, 9.4 * 1.12, i.w - 28.0) * 22.1 + 32.0).ceil()),
        _ => i.h,
    }
}

/// Chữ chiếm mấy dòng khi mỗi chữ cái rộng `letter` và mỗi dòng rộng `room`.
fn rows(text: &str, letter: f64, room: f64) -> f64 {
    text.split('\n').map(|l| (l.chars().count() as f64 * letter / room.max(letter)).ceil().max(1.0)).sum()
}

/// Nới món cho vừa chữ của nó. Ô và chữ rời cao thêm; ghi chú thì màn Board tự kéo dài theo chữ. Cỡ ở đây là ước lượng,
/// chạm vào món là màn Board đo lại.
pub(crate) fn fit(i: BoardItem) -> BoardItem {
    let size = if i.size > 0.0 { i.size } else { 17.0 };
    let letter = size * if i.hand { 0.46 } else { 0.58 };
    let high = |room: f64| rows(&i.text, letter, room) * size * 1.2;
    let (w, h) = match i.kind {
        ItemKind::Shape => {
            let (w, h) = (if i.w > 0.0 { i.w } else { 150.0 }, if i.h > 0.0 { i.h } else { 64.0 });
            let need = shape::tall_for(&i.look, w, h, high);
            if need > h { (w, need) } else { (i.w, i.h) }
        }
        ItemKind::Text => {
            let long = i.text.lines().map(|l| l.chars().count()).max().unwrap_or(0) as f64 * letter;
            let w = if i.fixed && i.w > 0.0 { i.w } else { long.min(size * 22.0).ceil() + 6.0 };
            (w, high(w.max(letter)).ceil())
        }
        _ => (i.w, i.h),
    };
    BoardItem { w, h, ..i }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(key: &str, kind: PieceKind, x: f64, y: f64) -> Piece {
        Piece { key: key.into(), kind, text: key.into(), x, y, ..Piece::default() }
    }

    fn drawn(items: Vec<Piece>, arrows: &[(&str, &str)]) -> Vec<BoardItem> {
        let arrows = arrows.iter().map(|(a, b)| Tie { from: (*a).into(), to: (*b).into() }).collect();
        let mut n = 0;
        Scene { name: "Moodboard".into(), items, arrows }.items("b", 5, Spot { x: 100.0, y: 50.0 }, 3.0, || {
            n += 1;
            format!("i{n}")
        })
    }

    fn named<'a>(all: &'a [BoardItem], text: &str) -> &'a BoardItem {
        all.iter().find(|i| i.text == text).unwrap()
    }

    #[test]
    fn a_drawing_keeps_its_layout_and_moves_as_a_whole() {
        let all = drawn(vec![piece("a", PieceKind::Note, -400.0, 0.0), piece("b", PieceKind::Shape, 0.0, 30.0)], &[("a", "b"), ("a", "a"), ("a", "lạ")]);
        let (a, b) = (named(&all, "a"), named(&all, "b"));
        assert_eq!((a.x, a.y, b.x, b.y), (100.0, 50.0, 500.0, 80.0));
        assert_eq!((a.hue, b.hue, b.look.as_str()), (Some(Hue::Yellow), None, "round"));
        assert_eq!((all.len(), all[2].from.as_ref(), all[2].to.as_ref()), (3, Some(&a.id), Some(&b.id)));
        assert!(all.iter().enumerate().all(|(n, i)| i.z == 3.0 + n as f64 && i.board == "b" && i.created == Some(5)));
        assert!(drawn(vec![], &[]).is_empty());
    }

    #[test]
    fn a_frame_holds_what_stands_in_it_and_grows_around_it() {
        let frame = |key, y| Piece { w: 300.0, h: 200.0, ..piece(key, PieceKind::Frame, 0.0, y) };
        let long = Piece { text: "Một câu khá dài. ".repeat(20), ..piece("dài", PieceKind::Note, 20.0, 40.0) };
        let all = drawn(vec![piece("trong", PieceKind::Note, 20.0, 130.0), frame("trên", 0.0), long, frame("dưới", 240.0), piece("chót", PieceKind::Text, 20.0, 300.0)], &[]);
        let (top, low, kid, last) = (named(&all, "trên"), named(&all, "dưới"), named(&all, "trong"), named(&all, "chót"));
        assert_eq!((kid.frame.as_ref(), last.frame.as_ref()), (Some(&top.id), Some(&low.id)));
        assert!(top.z < kid.z && low.z < kid.z);
        // Ghi chú dài đẩy ghi chú dưới nó xuống, khung trên cao thêm, và cả khung dưới xuống theo.
        assert!(kid.y > 50.0 + 130.0 && kid.y + kid.h < top.y + top.h);
        assert!(low.y > top.y + top.h);
        // Món đứng cách mép trái 20 nên khung nới ra cho đủ lề.
        assert_eq!((last.x - low.x, last.y - low.y), (PAD, 60.0));
    }

    #[test]
    fn a_shape_is_tall_enough_for_its_words() {
        for look in shape::LIBRARY.iter().flat_map(|(_, shapes)| shapes.iter()).map(|(look, _)| *look) {
            let i = fit(BoardItem { kind: ItemKind::Shape, look: look.into(), text: "Kiểm tra lại đơn hàng của khách ".repeat(5), w: 220.0, h: 64.0, ..BoardItem::default() });
            let [top, right, bottom, left] = shape::inset(look, i.w, i.h);
            assert_eq!(i.w, 220.0, "{look}");
            assert!(rows(&i.text, 17.0 * 0.58, i.w - left - right) * 20.4 < i.h - top - bottom, "{look}: {}", i.h);
        }
        let short = fit(BoardItem { kind: ItemKind::Shape, look: "round".into(), text: "Mở app".into(), w: 150.0, h: 64.0, ..BoardItem::default() });
        assert_eq!((short.w, short.h), (150.0, 64.0));
    }

    #[test]
    fn odd_numbers_still_give_a_board_you_can_find() {
        let all = drawn(vec![Piece { w: -5.0, h: 1e9, ..piece("a", PieceKind::Shape, 1e300, 0.0) }, Piece { shape: "hình lạ".into(), ..piece("b", PieceKind::Shape, 0.0, 0.0) }], &[]);
        assert!(all.iter().all(|i| i.x <= 100.0 + FAR && i.w > 0.0 && i.h <= 4000.0 && i.look == "round"));
        let many = (0..900_i32).map(|n| piece("x", PieceKind::Note, 0.0, f64::from(n))).collect();
        assert_eq!(drawn(many, &[]).len(), PIECES);
    }
}
