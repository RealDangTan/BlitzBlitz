//! Xếp chỗ cho một mẫu. File mẫu chỉ kể món nào nằm cạnh món nào; chỗ đứng tính ở đây theo độ dài thật của chữ, nên bản
//! tiếng Anh dài ngắn khác đi vẫn không món nào đè lên món nào.
//!
//! | `is` | Là gì |
//! |---|---|
//! | `row`, `col`, `grid` | Xếp ngang, xếp dọc, xếp lưới `cols` cột |
//! | `free` | Vùng `w` x `h`, món bên trong đứng đúng chỗ `x`, `y` |
//! | `frame` | Khung có tên; `ask` là câu gợi ý in nhỏ ở đầu khung |
//! | `lanes` | Bảng: mỗi hàng là một khung, mỗi cột một đầu đề, mỗi ô vài ghi chú |
//! | `notes` | Vài ghi chú cùng màu, xếp `cols` cột |
//! | `note`, `box`, `text`, `pic`, `dot`, `path` | Một món: ghi chú, ô, chữ, ô ảnh, chấm màu, nét bút |
//! | `space` | Khoảng trống |

use crate::geo::{Rect, near};
use crate::thing::{INK, Thing, lines};
use blitz_core::model::{BoardItem, ItemKind};
use blitz_core::{Hue, Id, t};
use serde::Deserialize;
use std::ops::Deref;

/// Lề trong của khung.
const PAD: f64 = 24.0;
/// Nhãn của khung nhô khỏi mép trên chừng này, và đồ trong khung bắt đầu thấp hơn mép trên chừng kia.
const TAB: f64 = 22.0;
const HEAD: f64 = 34.0;
/// Bề ngang một chữ đậm so với cỡ chữ, và của chữ viết tay. Nới ra một chút để chỗ chừa không bị hụt.
const BOLD: f64 = 0.58;
const HAND: f64 = 0.46;

/// Chữ trong file là tiếng Việt, đọc vào là đã theo ngôn ngữ đang dùng.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(from = "String")]
pub struct Words(String);

impl From<String> for Words {
    fn from(vi: String) -> Words {
        Words(t!(&vi).to_owned())
    }
}

impl Deref for Words {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "is", rename_all = "lowercase", deny_unknown_fields)]
pub enum Node {
    Row {
        of: Vec<Node>,
        #[serde(default = "gap")]
        gap: f64,
        /// Canh giữa theo chiều còn lại.
        #[serde(default)]
        mid: bool,
    },
    Col {
        of: Vec<Node>,
        #[serde(default = "gap")]
        gap: f64,
        #[serde(default)]
        mid: bool,
        /// Bề ngang ít nhất.
        #[serde(default)]
        w: f64,
    },
    Grid {
        of: Vec<Node>,
        cols: usize,
        #[serde(default = "gap")]
        gap: f64,
    },
    Free {
        of: Vec<Pinned>,
        w: f64,
        h: f64,
    },
    Frame {
        text: Words,
        hue: Hue,
        #[serde(default)]
        ask: Words,
        #[serde(default)]
        of: Vec<Node>,
        #[serde(default = "gap")]
        gap: f64,
        #[serde(default)]
        w: f64,
        #[serde(default)]
        id: Id,
    },
    Lanes {
        #[serde(default)]
        heads: Vec<Words>,
        #[serde(default)]
        hue: Option<Hue>,
        w: f64,
        rows: Vec<Lane>,
    },
    Notes {
        of: Vec<Words>,
        hue: Hue,
        #[serde(default = "one")]
        cols: usize,
        #[serde(default = "note_w")]
        w: f64,
    },
    Note {
        text: Words,
        hue: Hue,
        #[serde(default = "note_w")]
        w: f64,
        #[serde(default)]
        id: Id,
    },
    Box {
        text: Words,
        #[serde(default)]
        hue: Option<Hue>,
        /// `round`, `rect`, `oval`, `diamond`.
        #[serde(default)]
        look: String,
        #[serde(default = "box_w")]
        w: f64,
        /// Bề cao ít nhất.
        #[serde(default)]
        h: f64,
        #[serde(default)]
        id: Id,
    },
    Text {
        text: Words,
        #[serde(default = "text_size")]
        size: f64,
        w: f64,
        #[serde(default)]
        hand: bool,
        #[serde(default)]
        ink: String,
    },
    Pic {
        w: f64,
        h: f64,
    },
    Dot {
        ink: String,
    },
    Path {
        d: String,
        w: f64,
        h: f64,
        #[serde(default)]
        ink: String,
        #[serde(default)]
        size: f64,
    },
    Space {
        #[serde(default)]
        w: f64,
        #[serde(default)]
        h: f64,
    },
}

/// Một món đứng đúng chỗ trong vùng `free`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pinned {
    x: f64,
    y: f64,
    node: Node,
}

/// Một hàng của bảng. Ô nào chưa có gì thì để danh sách rỗng.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lane {
    text: Words,
    hue: Hue,
    #[serde(default)]
    ask: Words,
    cells: Vec<Vec<Words>>,
}

fn gap() -> f64 {
    16.0
}
fn one() -> usize {
    1
}
fn note_w() -> f64 {
    180.0
}
fn box_w() -> f64 {
    170.0
}
fn text_size() -> f64 {
    18.0
}

/// Mực của câu gợi ý, nhạt hơn chữ thường.
pub const SOFT: &str = "#4b5178";

/// Các món đã xếp, và khung đang chứa món tiếp theo.
#[derive(Default)]
pub struct Sheet {
    pub items: Vec<Thing>,
    frame: Option<Id>,
}

impl Sheet {
    /// Món không có tên trong file thì lấy số thứ tự làm tên.
    pub fn put(&mut self, id: &str, item: BoardItem) -> Id {
        let id = if id.is_empty() { format!("#{}", self.items.len()) } else { id.to_owned() };
        self.items.push(Thing { item: BoardItem { id: id.clone(), frame: self.frame.clone(), ..item }, task: None });
        id
    }
}

/// Các cỡ xếp nối nhau thành hàng: tổng theo chiều xếp, và lớn nhất theo chiều kia.
fn line(all: impl Iterator<Item = (f64, f64)>, gap: f64) -> (f64, f64) {
    let (n, along, across) = all.fold((0.0, 0.0, 0.0), |(n, a, b): (f64, f64, f64), (along, across)| (n + 1.0, a + along, b.max(across)));
    (along + gap * (n - 1.0).max(0.0), across)
}

fn turned((a, b): (f64, f64)) -> (f64, f64) {
    (b, a)
}

fn tall(words: &str, size: f64, w: f64, hand: bool) -> f64 {
    let n = w / (size * if hand { HAND } else { BOLD });
    (words.split('\n').map(|l| lines(l, n)).sum::<f64>() * size * 1.2).ceil()
}

fn hint(ask: &Words, w: f64) -> Node {
    Node::Text { text: ask.clone(), size: 16.0, w, hand: false, ink: SOFT.into() }
}

impl Node {
    /// Dạng viết gọn mở ra thành các món thật.
    fn opened(&self) -> Option<Node> {
        match self {
            Node::Notes { of, hue, cols, w } => {
                let of = of.iter().map(|text| Node::Note { text: text.clone(), hue: *hue, w: *w, id: Id::new() }).collect();
                Some(Node::Grid { of, cols: *cols, gap: gap() })
            }
            Node::Lanes { heads, hue, w, rows } => {
                let head = |text: &Words| Node::Box { text: text.clone(), hue: *hue, look: String::new(), w: *w, h: 0.0, id: Id::new() };
                let heads = [Node::Space { w: PAD - gap(), h: 0.0 }].into_iter().chain(heads.iter().map(head)).collect::<Vec<_>>();
                let lane = |l: &Lane| {
                    let cell = |notes: &Vec<Words>| Node::Col { of: vec![Node::Notes { of: notes.clone(), hue: l.hue, cols: 1, w: *w }], gap: gap(), mid: false, w: *w };
                    let cells = Node::Row { of: l.cells.iter().map(cell).collect(), gap: gap(), mid: false };
                    Node::Frame { text: l.text.clone(), hue: l.hue, ask: l.ask.clone(), of: vec![cells], gap: gap(), w: 0.0, id: Id::new() }
                };
                let top = (heads.len() > 1).then_some(Node::Row { of: heads, gap: gap(), mid: false });
                Some(Node::Col { of: top.into_iter().chain(rows.iter().map(lane)).collect(), gap: gap(), mid: false, w: 0.0 })
            }
            _ => None,
        }
    }

    /// Món mà nút này vẽ ra, còn chưa có chỗ đứng.
    fn item(&self) -> Option<(&str, BoardItem)> {
        let of = |kind, w: f64, h: f64| BoardItem { kind, w, h, ..BoardItem::default() };
        let inked = |ink: &String| if ink.is_empty() { INK.to_owned() } else { ink.clone() };
        Some(match self {
            Node::Note { text, hue, w, id } => (id.as_str(), BoardItem { text: text.to_string(), hue: Some(*hue), ..of(ItemKind::Note, *w, 76.0) }),
            Node::Box { text, hue, look, w, h, id } => {
                // Hình thoi và ô tròn hẹp dần về hai đầu, nên chữ còn ít chỗ hơn.
                let (side, high) = match look.as_str() {
                    "diamond" => (100.0, 54.0),
                    "oval" => (54.0, 34.0),
                    _ => (30.0, 28.0),
                };
                let h = (tall(text, 17.0, w - side, false) + high).max(*h).max(52.0);
                (id.as_str(), BoardItem { text: text.to_string(), hue: *hue, look: look.clone(), ..of(ItemKind::Shape, *w, h) })
            }
            Node::Text { text, size, w, hand, ink } => {
                let h = tall(text, *size, *w, *hand);
                ("", BoardItem { text: text.to_string(), size: *size, hand: *hand, ink: inked(ink), fixed: true, ..of(ItemKind::Text, *w, h) })
            }
            Node::Pic { w, h } => ("", of(ItemKind::Image, *w, *h)),
            Node::Dot { ink } => ("", BoardItem { look: "dot".into(), ink: ink.clone(), ..of(ItemKind::Shape, 0.0, 0.0) }),
            Node::Path { d, w, h, ink, size } => ("", BoardItem { path: d.clone(), look: "pen".into(), ink: inked(ink), size: *size, ..of(ItemKind::Ink, *w, *h) }),
            _ => return None,
        })
    }

    /// Cỡ nhỏ nhất mà mọi thứ bên trong vẫn vừa.
    pub fn size(&self) -> (f64, f64) {
        if let Some(open) = self.opened() {
            return open.size();
        }
        if let Some((_, item)) = self.item() {
            return Thing { item, task: None }.size();
        }
        match self {
            Node::Row { of, gap, .. } => line(of.iter().map(Node::size), *gap),
            Node::Col { of, gap, w, .. } => {
                let (h, widest) = line(of.iter().map(|n| turned(n.size())), *gap);
                (widest.max(*w), h)
            }
            Node::Grid { of, cols, gap } => {
                let (w, rows) = cells(of, *cols);
                let across = (*cols).min(of.len()) as f64;
                (across * w + gap * (across - 1.0).max(0.0), line(rows.into_iter().map(|h| (h, 0.0)), *gap).0)
            }
            Node::Free { w, h, .. } | Node::Space { w, h } => (*w, *h),
            Node::Frame { text, ask, of, gap, w, .. } => {
                let (kids, high) = turned(line(of.iter().map(|n| turned(n.size())), *gap));
                // Nhãn không rộng quá 88% khung, xem `MoodFrame`.
                let tab = (crate::thing::width_of(text) * 16.0 * BOLD + 44.0) / 0.88;
                let inner = kids.max(w - 2.0 * PAD).max(tab - 2.0 * PAD);
                (inner + 2.0 * PAD, TAB + HEAD + said(ask, inner) + high + PAD)
            }
            _ => (0.0, 0.0),
        }
    }

    /// Khung thì giãn ra cho bằng khung bên cạnh, còn các món khác giữ nguyên cỡ.
    fn grows(&self) -> bool {
        match self {
            Node::Frame { .. } | Node::Lanes { .. } => true,
            Node::Row { of, .. } | Node::Col { of, .. } | Node::Grid { of, .. } => of.iter().any(Node::grows),
            _ => false,
        }
    }

    /// Đặt mọi thứ vào `r`. `r` không nhỏ hơn [`Node::size`].
    pub fn place(&self, r: Rect, on: &mut Sheet) {
        if let Some(open) = self.opened() {
            return open.place(r, on);
        }
        if let Some((id, item)) = self.item() {
            on.put(id, BoardItem { x: near(r.x), y: near(r.y), ..item });
            return;
        }
        match self {
            Node::Row { of, gap, mid } => stack(of, *gap, *mid, r, true, on),
            Node::Col { of, gap, mid, .. } => stack(of, *gap, *mid, r, false, on),
            Node::Grid { of, cols, gap } => {
                let ((w, rows), size) = (cells(of, *cols), self.size());
                let grows = self.grows();
                let more = |free: f64, n: usize| if grows { free.max(0.0) / n.max(1) as f64 } else { 0.0 };
                let w = w + more(r.w - size.0, (*cols).min(of.len()));
                let down = more(r.h - size.1, rows.len());
                let mut y = r.y;
                for (row, h) in of.chunks((*cols).max(1)).zip(rows) {
                    for (i, node) in row.iter().enumerate() {
                        node.place(Rect { x: r.x + i as f64 * (w + gap), y, w, h: h + down }, on);
                    }
                    y += h + down + gap;
                }
            }
            Node::Free { of, .. } => {
                for p in of {
                    let (w, h) = p.node.size();
                    p.node.place(Rect { x: r.x + p.x, y: r.y + p.y, w, h }, on);
                }
            }
            Node::Frame { text, hue, ask, of, gap, id, .. } => {
                let frame = BoardItem { kind: ItemKind::Frame, x: near(r.x), y: near(r.y + TAB), w: near(r.w), h: near(r.h - TAB), text: text.to_string(), hue: Some(*hue), ..BoardItem::default() };
                let own = on.put(id, frame);
                let outer = on.frame.replace(own);
                let (x, w, top) = (r.x + PAD, r.w - 2.0 * PAD, r.y + TAB + HEAD);
                if !ask.is_empty() {
                    hint(ask, near(w)).place(Rect { x, y: top, w, h: 0.0 }, on);
                }
                let y = top + said(ask, self.size().0 - 2.0 * PAD);
                stack(of, *gap, false, Rect { x, y, w, h: r.y + r.h - PAD - y }, false, on);
                on.frame = outer;
            }
            _ => {}
        }
    }
}

/// Câu gợi ý ở đầu khung chiếm bao nhiêu, kể cả khoảng trống dưới nó.
fn said(ask: &Words, w: f64) -> f64 {
    if ask.is_empty() { 0.0 } else { tall(ask, 16.0, w, false) + 14.0 }
}

/// Bề ngang chung của các ô trong lưới, và bề cao từng hàng.
fn cells(of: &[Node], cols: usize) -> (f64, Vec<f64>) {
    let sizes: Vec<(f64, f64)> = of.iter().map(Node::size).collect();
    let w = sizes.iter().map(|s| s.0).fold(0.0, f64::max);
    (w, sizes.chunks(cols.max(1)).map(|row| row.iter().map(|s| s.1).fold(0.0, f64::max)).collect())
}

/// Xếp nối nhau theo chiều ngang (`flat`) hoặc dọc. Chỗ thừa chia đều cho những thứ giãn được.
fn stack(of: &[Node], gap: f64, mid: bool, r: Rect, flat: bool, on: &mut Sheet) {
    let turn = |s: (f64, f64)| if flat { s } else { turned(s) };
    let (long, wide) = turn((r.w, r.h));
    let all = line(of.iter().map(|n| turn(n.size())), gap).0;
    let growing = of.iter().filter(|n| n.grows()).count();
    let more = if growing > 0 { (long - all).max(0.0) / growing as f64 } else { 0.0 };
    let mut at = 0.0;
    for node in of {
        let (mut along, mut across) = turn(node.size());
        let mut aside = 0.0;
        if node.grows() {
            (along, across) = (along + more, across.max(wide));
        } else if mid {
            aside = ((wide - across) / 2.0).max(0.0);
        }
        let ((x, y), (w, h)) = (turn((at, aside)), turn((along, across)));
        node.place(Rect { x: r.x + x, y: r.y + y, w, h }, on);
        at += along + gap;
    }
}
