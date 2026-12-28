//! Món mới từ khay công cụ: kéo thẳng ra mặt vẽ, kéo trên mặt vẽ cho đúng cỡ mình muốn, hoặc bấm một cái để lấy cỡ có sẵn.

use super::bench::{Bench, TRAY, on_ui};
use super::gesture::{Finger, at, least};
use super::ops::{card_corner, changed, shift};
use super::state::{Lifted, Side, Sketch, Tool};
use super::tray::tray_wide;
use crate::prelude::*;
use blitz_core::shape;
use std::cell::OnceCell;
use std::collections::HashSet;
use std::rc::Rc;

/// Màu lần lượt của ghi chú mới khi người dùng chưa chọn màu.
const NOTE_HUES: [Hue; 6] = [Hue::Yellow, Hue::Pink, Hue::Sky, Hue::Coral, Hue::Mint, Hue::Grape];
const NOTE_TILTS: [f64; 4] = [-1.5, 2.0, 1.0, -2.0];

impl Bench {
    /// Món mà công cụ này làm ra, ở cỡ có sẵn, khi con trỏ đứng ở `p`. Bút và Task không làm ra món nào ngay.
    pub fn made(self, tool: Tool, p: Spot) -> Option<Thing> {
        let o = self.options.get_untracked();
        let n = self.peek_all().len();
        let item = match tool {
            Tool::Note => {
                let hue = Hue::parse(o.note).filter(|_| !o.note.is_empty()).or(Some(NOTE_HUES[n % 6]));
                let mut note = BoardItem { hue, tilt: NOTE_TILTS[n % 4], ..self.fresh(ItemKind::Note, p.x - 73.0, p.y - 40.0) };
                wash_own(&mut note, &o.note_own);
                note
            }
            Tool::Shape if o.shape.look == "frame" => {
                BoardItem { w: 320.0, h: 240.0, hue: o.shape.hue.or(Some(Hue::Mint)), paint: o.shape.paint.clone(), ..self.fresh(ItemKind::Frame, p.x - 160.0, p.y - 30.0) }
            }
            Tool::Shape => {
                let (w, h) = shape::size(&o.shape.look);
                self.styled(tool, BoardItem { w, h, ..self.fresh(ItemKind::Shape, near(p.x - w / 2.0), near(p.y - h / 2.0)) })
            }
            Tool::Text => self.styled(tool, self.fresh(ItemKind::Text, p.x, p.y - near(o.text.size * 0.7))),
            Tool::Arrow => {
                let a = Some(Spot { x: p.x - 110.0, y: p.y + 56.0 });
                self.styled(tool, BoardItem { a, b: Some(p), ..self.fresh(ItemKind::Arrow, 0.0, 0.0) })
            }
            Tool::Stamp => {
                // Dán tay thì mỗi cái nghiêng một chút.
                let tilt = (js_sys::Math::random() * 24.0 - 12.0).round();
                BoardItem { w: STAMP, h: STAMP, tilt, look: o.stamp.into(), ..self.fresh(ItemKind::Stamp, p.x - STAMP / 2.0, p.y - STAMP / 2.0) }
            }
            Tool::Image => {
                let (w, h) = pic_size((0.0, 0.0), PIC);
                BoardItem { w, h, ..self.fresh(ItemKind::Image, p.x - w / 2.0, p.y - h / 2.0) }
            }
            Tool::Select | Tool::Pen | Tool::Task => return None,
        };
        Some(self.fit_text(Thing { item: BoardItem { z: self.top(), ..item }, task: None }, f64::INFINITY))
    }

    fn set_down(self, item: BoardItem) {
        let (frame, words) = (item.kind == ItemKind::Frame, !matches!(item.kind, ItemKind::Arrow | ItemKind::Image | ItemKind::Stamp));
        self.put(vec![item], words);
        if frame {
            let joined = self.rehome(|_| true);
            self.commit_soon(joined);
        }
    }

    /// Lấy một hình từ thư viện: đặt nó có tâm ở `at`, hoặc vào một chỗ trống. Lần sau cầm công cụ Hình cũng là hình này.
    pub fn add_shape(self, look: &str, at: Option<Spot>) {
        let (w, h) = shape::size(look);
        let p = at.unwrap_or_else(|| {
            let corner = self.open_spots(&[(w, h)])[0];
            Spot { x: corner.x + w / 2.0, y: corner.y + h / 2.0 }
        });
        self.options.update(|o| o.shape.look = look.to_owned());
        if let Some(t) = self.made(Tool::Shape, p) {
            self.put(vec![t.item], false);
        }
    }

    /// Bấm khi đang cầm ghi chú, hình hoặc chữ: đặt món đó xuống.
    pub fn tap(self, e: ev::MouseEvent) {
        let tool = self.tool.get_untracked();
        if self.moved.get_value() || self.hand.get_untracked() || !matches!(tool, Tool::Note | Tool::Shape | Tool::Text) || on_ui(&e, "") {
            return;
        }
        if let Some(t) = self.made(tool, self.spot_of(&e)) {
            self.set_down(t.item);
        }
    }

    /// Đang cầm ghi chú, hình hoặc chữ mà kéo trên mặt vẽ: món to đúng bằng khung vừa kéo. Giữ Shift thì thành hình vuông.
    pub fn stretch(self, f: Finger, tool: Tool) {
        self.flush();
        let from = self.spot(f.x, f.y);
        let Some(base) = self.made(tool, from) else { return };
        let id = base.id.clone();
        let others = Rc::new(self.others(&HashSet::new()));
        let rows = others.clone();
        // Góc đang kéo cũng hút thẳng hàng với các món khác, trừ khi phải giữ hình vuông.
        let sized = Rc::new(move |e: &ev::PointerEvent| {
            let (to, even) = (self.spot_of(e), e.shift_key());
            let draw = |to: Spot| drawn(from, to, least(base.what()), even);
            let (dx, dy) = if even { (0.0, 0.0) } else { self.tug(&draw(to), &rows, pulled_corner(from, to), e) };
            let r = draw(Spot { x: to.x + dx, y: to.y + dy });
            changed(&base, |i| (i.x, i.y, i.w, i.h) = (r.x, r.y, r.w, r.h))
        });
        let live = sized.clone();
        // Chữ chưa gõ thì chưa có gì để thấy, nên chỉ hiện khung.
        let go = move |e: &ev::PointerEvent| {
            let t = live(e);
            self.line_up(&t.rect(), &others, pulled_corner(from, self.spot_of(e)), e);
            if tool == Tool::Text {
                self.sketch.set(Sketch::Sweep(t.rect()));
            } else {
                self.hold(changed(&t, |i| i.tilt = 0.0));
            }
        };
        self.follow(f, go, move |e, moved| {
            self.sketch.set(Sketch::None);
            self.held.set_value(HashSet::new());
            if !moved {
                return;
            }
            if e.type_() == "pointercancel" {
                self.forget(&id);
                return;
            }
            let now = changed(&sized(e), |i| i.fixed = tool == Tool::Text);
            self.set_down(self.fit_text(now, f64::INFINITY).item);
        });
    }

    /// Nhấn một món trên khay rồi kéo nó ra mặt vẽ. Chỉ bấm thì nút trên khay tự lo.
    pub fn lift(self, e: &ev::PointerEvent, tool: Tool) {
        if e.button() != 0 || !e.is_primary() {
            return;
        }
        let (x, y) = at(e);
        let f = Finger { id: e.pointer_id(), x, y, slack: if self.touch { 10.0 } else { 5.0 } };
        let base: Rc<OnceCell<Option<Thing>>> = Rc::default();
        let live = base.clone();
        let others = OnceCell::new();
        let go = move |e: &ev::PointerEvent| {
            let base = live.get_or_init(|| {
                self.end_writing();
                self.end_naming();
                self.flush();
                self.shut_card();
                self.picked.set(vec![]);
                self.made(tool, Spot::default())
            });
            let (x, y) = at(e);
            let (seen, p) = (self.in_view(x, y), self.spot(x, y));
            let out = self.on_ground(seen);
            self.lifted.set(Some(Lifted { tool, at: seen, art: !out || base.is_none() }));
            let Some(t) = base else { return };
            let others = others.get_or_init(|| self.others(&HashSet::from([t.id.clone()])));
            if !out {
                self.forget(&t.id);
                self.show_hook(None);
                self.guides.set(vec![]);
                return;
            }
            let now = changed(t, |i| shift(i, p.x, p.y));
            self.hold(if t.is_link() { self.tied(&now, false, p) } else { self.snapped(&now, others, e) });
        };
        self.follow(f, go, move |e, moved| {
            self.lifted.set(None);
            self.show_hook(None);
            self.held.set_value(HashSet::new());
            if !moved {
                return;
            }
            let (x, y) = at(e);
            let item = base.get().cloned().flatten();
            if e.type_() == "pointercancel" || !self.on_ground(self.in_view(x, y)) {
                if let Some(t) = item {
                    self.forget(&t.id);
                }
                return;
            }
            let side = |side: Side| {
                if self.side.with_untracked(|s| s.as_ref() != Some(&side)) {
                    self.open_side(side);
                }
            };
            // Bản tạm là món đúng như đang thấy dưới con trỏ.
            if let Some(now) = item.and_then(|t| self.peek(&t.id)) {
                self.set_down(now.item.clone());
            }
            match tool {
                Tool::Image => side(Side::Image),
                Tool::Task => {
                    let p = self.spot(x, y);
                    side(Side::Task);
                    self.tool.set(Tool::Select);
                    self.aimed.set(Some(card_corner(p)));
                }
                Tool::Pen if self.tool.get_untracked() != Tool::Pen || self.hand.get_untracked() => self.take_tool(Tool::Pen),
                _ => {}
            }
        });
    }

    /// Điểm này của màn hình là mặt vẽ, không phải khay hay ngoài rìa.
    fn on_ground(self, p: Spot) -> bool {
        let s = self.size.get_untracked();
        let high = if self.phone { TRAY } else { 104.0 };
        let tray = p.y > s.h - high && (p.x - s.w / 2.0).abs() < tray_wide(s.w, self.phone) / 2.0;
        !tray && (0.0..=s.w).contains(&p.x) && (0.0..=s.h).contains(&p.y)
    }
}

/// Kéo từ `from` tới `to` thì góc nào của khung đi theo tay.
fn pulled_corner(from: Spot, to: Spot) -> &'static str {
    match (to.y < from.y, to.x < from.x) {
        (true, true) => "nw",
        (true, false) => "ne",
        (false, true) => "sw",
        (false, false) => "se",
    }
}

/// Khung đang kéo từ `from` tới `to`, không nhỏ hơn `least`. `even` là giữ hình vuông.
fn drawn(from: Spot, to: Spot, least: (f64, f64), even: bool) -> Rect {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let (mut w, mut h) = (near(dx.abs().max(least.0)), near(dy.abs().max(least.1)));
    if even {
        (w, h) = (w.max(h), w.max(h));
    }
    Rect { x: if dx < 0.0 { from.x - w } else { from.x }, y: if dy < 0.0 { from.y - h } else { from.y }, w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawn_item_fills_the_dragged_box() {
        let p = |x: f64, y: f64| Spot { x, y };
        let r = |x: f64, y: f64, w: f64, h: f64| Rect { x, y, w, h };
        let least = (90.0, 48.0);
        assert_eq!(drawn(p(100.0, 100.0), p(400.0, 260.0), least, false), r(100.0, 100.0, 300.0, 160.0));
        // Kéo ngược lên góc trên trái thì điểm bắt đầu là góc dưới phải.
        assert_eq!(drawn(p(100.0, 100.0), p(-100.0, 40.0), least, false), r(-100.0, 40.0, 200.0, 60.0));
        assert_eq!(drawn(p(100.0, 100.0), p(110.0, 90.0), least, false), r(100.0, 52.0, 90.0, 48.0));
        assert_eq!(drawn(p(0.0, 0.0), p(200.0, 80.0), least, true), r(0.0, 0.0, 200.0, 200.0));
    }
}
