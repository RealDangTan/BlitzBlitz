//! Cắt ảnh. Hai cách như trong Figma: giữ Ctrl rồi kéo cạnh hay góc, hoặc bấm đúp để vào chế độ cắt. Bản ghi chỉ nhớ phần
//! được giữ lại, nên lúc nào cũng nới ra lại được cả tấm.

use super::bench::Bench;
use super::gesture::{Finger, anchored};
use super::scene::One;
use crate::prelude::*;
use std::collections::HashSet;

/// Cạnh nhỏ nhất của phần được giữ lại.
const LEAST: f64 = 20.0;

impl Bench {
    /// Vào chế độ cắt. Chọn món khác, cầm công cụ khác hay bỏ chọn thì tự thoát ra.
    pub fn start_crop(self, id: &str) {
        self.pick(vec![id.to_owned()]);
        self.cropping.set(id.to_owned());
    }

    pub fn end_crop(self) {
        self.cropping.set(Id::new());
    }

    /// Ảnh đang ở chế độ cắt.
    pub fn in_crop(self) -> Option<Id> {
        self.sel().filter(|id| self.cropping.with(|c| c == id))
    }

    pub fn is_cropping(self) -> bool {
        untrack(|| self.in_crop()).is_some()
    }

    /// Cả tấm ảnh nằm ở đâu trên board. `None` khi chưa đọc được cỡ thật của ảnh.
    pub fn whole(self, t: &Thing) -> Option<Rect> {
        t.whole(self.real.with(|r| r.get(&t.art()).copied()))
    }

    /// `t` sau khi kéo `grip` đi `by` để cắt. Chưa biết cỡ ảnh thì chưa cắt được, nên giữ nguyên.
    pub fn cut(self, t: &Thing, grip: &str, by: Spot) -> Thing {
        untrack(|| self.whole(t)).map_or_else(|| t.clone(), |whole| cut(t, whole, grip, by))
    }

    /// Đang ở chế độ cắt mà kéo bên trong khung: khung đứng yên, ảnh chạy bên dưới.
    pub fn slide(self, f: Finger, t: One) {
        self.flush();
        let (from, id) = (self.spot(f.x, f.y), t.id.clone());
        let go = move |e: &ev::PointerEvent| {
            let to = self.spot_of(e);
            let by = spin(Spot { x: to.x - from.x, y: to.y - from.y }, Spot::default(), -t.turn());
            if let Some(whole) = untrack(|| self.whole(&t)) {
                self.hold(slid(&t, whole, by));
            }
        };
        self.follow(f, go, move |_, moved| {
            self.held.set_value(HashSet::new());
            if moved {
                self.commit(vec![id], vec![], |_, _| {});
            }
        });
    }

    /// Bỏ phần cắt: khung nới ra bằng cả tấm ảnh, ảnh đứng yên trên board.
    pub fn uncrop(self, id: &str) {
        self.flush();
        let Some(t) = self.peek(id) else { return };
        let Some(whole) = untrack(|| self.whole(&t)) else { return };
        let now = anchored(&t, &t.framed(whole, whole)).item;
        self.alter(&[id.to_owned()], |i| (i.x, i.y, i.w, i.h, i.crop) = (now.x, now.y, now.w, now.h, now.crop));
    }
}

/// Kéo một góc hay một cạnh để cắt: khung đổi, còn ảnh đứng yên. Khung không ra khỏi ảnh.
fn cut(t: &Thing, whole: Rect, grip: &str, by: Spot) -> Thing {
    let r = t.rect();
    let (w, h) = (LEAST.min(r.w), LEAST.min(r.h));
    let (mut left, mut top, mut right, mut low) = (r.x, r.y, r.r(), r.b());
    if grip.contains('w') {
        left = (left + by.x).min(right - w).max(whole.x);
    }
    if grip.contains('e') {
        right = (right + by.x).max(left + w).min(whole.r());
    }
    if grip.contains('n') {
        top = (top + by.y).min(low - h).max(whole.y);
    }
    if grip.contains('s') {
        low = (low + by.y).max(top + h).min(whole.b());
    }
    anchored(t, &t.framed(Rect::edges(left, top, right, low), whole))
}

/// Dời ảnh đi `by` bên dưới khung, nhưng không để hở mép nào của khung.
fn slid(t: &Thing, whole: Rect, by: Spot) -> Thing {
    let r = t.rect();
    let x = (whole.x + by.x).min(r.x).max(r.r() - whole.w);
    let y = (whole.y + by.y).min(r.y).max(r.b() - whole.h);
    t.framed(r, Rect { x, y, ..whole })
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Crop;

    /// Ảnh 200 x 100 đặt ở (100, 0), cả tấm đang hiện.
    fn pic() -> (Thing, Rect) {
        let item = BoardItem { id: "a".into(), kind: ItemKind::Image, media: Some("m".into()), x: 100.0, w: 200.0, h: 100.0, ..BoardItem::default() };
        let t = Thing { item, task: None };
        let whole = t.whole(Some((800.0, 400.0))).unwrap();
        (t, whole)
    }

    fn by(x: f64, y: f64) -> Spot {
        Spot { x, y }
    }

    #[test]
    fn a_side_cuts_and_the_picture_stays_where_it_is() {
        let (t, whole) = pic();
        assert_eq!(whole, t.rect());
        let now = cut(&t, whole, "w", by(50.0, 9.0));
        assert_eq!((now.rect(), now.crop), (Rect { x: 150.0, y: 0.0, w: 150.0, h: 100.0 }, Some(Crop { x: 0.25, y: 0.0, w: 0.75, h: 1.0 })));
        assert_eq!(now.whole(None), Some(whole));
        // Kéo quá tay thì dừng ở mép ảnh, và về đủ cả tấm là hết cắt.
        let back = cut(&now, whole, "w", by(-900.0, 0.0));
        assert_eq!((back.rect(), back.crop), (t.rect(), None));
        assert_eq!(cut(&t, whole, "se", by(-900.0, -900.0)).size(), (LEAST, LEAST));
    }

    #[test]
    fn the_picture_slides_under_the_frame_without_a_gap() {
        let (t, whole) = pic();
        let half = cut(&t, whole, "e", by(-100.0, 0.0));
        let right = slid(&half, whole, by(-40.0, 30.0));
        assert_eq!((right.rect(), right.crop), (half.rect(), Some(Crop { x: 0.2, y: 0.0, w: 0.5, h: 1.0 })));
        assert_eq!(slid(&half, whole, by(-900.0, 0.0)).crop, Some(Crop { x: 0.5, y: 0.0, w: 0.5, h: 1.0 }));
        assert_eq!(slid(&half, whole, by(900.0, 0.0)).crop, half.crop);
    }

    #[test]
    fn a_picture_that_fills_a_slot_starts_from_what_is_seen() {
        let (t, _) = pic();
        // Ảnh vuông trong ô 200 x 100: phần trên và dưới đang nằm ngoài ô.
        let whole = t.whole(Some((50.0, 50.0))).unwrap();
        assert_eq!(whole, Rect { x: 100.0, y: -50.0, w: 200.0, h: 200.0 });
        assert_eq!(cut(&t, whole, "s", by(0.0, 20.0)).crop, Some(Crop { x: 0.0, y: 0.25, w: 1.0, h: 0.6 }));
    }

    #[test]
    fn a_turned_picture_keeps_its_far_side() {
        let (mut t, whole) = pic();
        t.item.tilt = 90.0;
        let now = cut(&t, whole, "e", by(-100.0, 0.0));
        // Mép trái của ảnh, sau khi xoay một phần tư vòng, là mép trên: nó phải đứng yên.
        assert_eq!((near(now.bounds().y), near(t.bounds().y)), (-50.0, -50.0));
        assert_eq!((now.w, now.crop), (100.0, Some(Crop { x: 0.0, y: 0.0, w: 0.5, h: 1.0 })));
    }
}
