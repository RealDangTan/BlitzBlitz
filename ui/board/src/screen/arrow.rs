//! Mũi tên: kéo ra, nối lại một đầu, và bám vào thứ ở gần con trỏ. Phần tính toán nằm ở `wire.rs`.

use super::bench::{Bench, on_ui};
use super::gesture::Finger;
use super::ops::changed;
use super::scene::One;
use super::state::{Sketch, Tool};
use crate::prelude::*;
use std::collections::HashSet;

/// Kéo ngắn hơn chừng này thì không phải là muốn vẽ mũi tên.
const SHORT: f64 = 24.0;

impl Bench {
    /// Đường của một mũi tên, vẽ lại khi nó hay thứ nó bám vào đổi chỗ. `None` khi một đầu không còn.
    pub fn wire(self, link: &Thing) -> Option<Wire> {
        wire_of(link, &|id: &str| self.see(id))
    }

    /// Khung của một món. Của mũi tên là khung quanh đường đi của nó.
    pub fn area(self, t: &Thing) -> Option<Rect> {
        if t.is_link() { self.wire(t).map(|w| w.span) } else { Some(t.bounds()) }
    }

    pub fn show_hook(self, hook: Option<Hook>) {
        if self.hook.with_untracked(|h| *h != hook) {
            self.hook.set(hook);
        }
    }

    /// Bao nhiêu điểm trên board thì bằng `px` điểm trên màn hình.
    pub fn reach(self, px: f64) -> f64 {
        px * 100.0 / self.camera.get_untracked().zoom
    }

    /// Chỗ mà một đầu của mũi tên `link` sẽ bám vào khi con trỏ ở `p`.
    fn hook_near(self, p: Spot, link: &str) -> Option<Hook> {
        let get = |id: &str| self.peek(id);
        hook(&self.peek_all(), p, self.reach(if self.touch { 22.0 } else { 14.0 }), |t| t.is_link() && leans(&t.id, link, &get))
    }

    /// Cầm mũi tên mà đưa chuột qua: cho thấy trước mũi tên sẽ bắt đầu từ đâu. Cầm sticker thì sticker đi theo chuột.
    pub fn hover(self, e: &ev::PointerEvent) {
        if self.tool.get_untracked() == Tool::Stamp {
            self.aim_stamp(e);
            return;
        }
        if self.tool.get_untracked() != Tool::Arrow || self.drag.with_value(Option::is_some) || e.pointer_type() == "touch" {
            return;
        }
        let off = on_ui(e, "") || self.hand.get_untracked();
        self.show_hook(if off { None } else { self.hook_near(self.spot_of(e), "") });
    }

    /// Chuột rời mặt vẽ. Đang kéo thì vẫn giữ, vì con trỏ còn có thể quay lại.
    pub fn unhover(self) {
        if self.drag.with_value(Option::is_none) {
            self.show_hook(None);
            self.aim.set(None);
        }
    }

    /// Điểm để canh cho đầu kia thẳng hàng.
    fn end_spot(self, link: &Thing, tail: bool) -> Option<Spot> {
        let (id, at) = if tail { (&link.from, link.a) } else { (&link.to, link.b) };
        match (id, at) {
            (None, at) => at,
            (Some(id), None) => self.peek(id).map(|t| t.rect()).map(|r| Spot { x: r.cx(), y: r.cy() }),
            _ => untrack(|| self.wire(link)).map(|w| if tail { w.tail } else { w.tip }),
        }
    }

    /// Đưa một đầu của mũi tên tới `p`: bám vào thứ ở gần, không có gì thì đứng tự do ở đó.
    pub fn tied(self, link: &Thing, tail: bool, p: Spot) -> Thing {
        let (other, there) = if tail { (&link.to, link.b) } else { (&link.from, link.a) };
        // Hai đầu cùng ở một món thì phải là hai chỗ rõ ràng trên viền, nếu không mũi tên cuộn lại thành một cục.
        let hook = self.hook_near(p, &link.id).filter(|h| other.as_ref() != Some(&h.id) || (h.at.is_some() && there.is_some() && h.at != there));
        let loose = || self.end_spot(link, !tail).map_or(p, |q| level(p, q, self.reach(6.0)));
        let (id, at) = hook.as_ref().map_or_else(|| (None, Some(loose())), |h| (Some(h.id.clone()), h.at));
        self.show_hook(hook);
        changed(link, |i| {
            if tail {
                (i.from, i.a) = (id.clone(), at);
            } else {
                (i.to, i.b) = (id.clone(), at);
            }
        })
    }

    /// Kéo một mũi tên ra bằng công cụ Mũi tên.
    pub fn pull(self, f: Finger) {
        self.flush();
        let p = self.spot(f.x, f.y);
        let draft = self.styled(Tool::Arrow, BoardItem { b: Some(p), ..self.fresh(ItemKind::Arrow, 0.0, 0.0) });
        self.pull_from(f, self.tied(&Thing { item: draft, task: None }, true, p), |_| {});
    }

    /// Kéo mũi của `draft` tới một chỗ khác, đuôi đứng yên. `tapped` chạy khi chỉ bấm.
    pub fn pull_from(self, f: Finger, draft: Thing, tapped: impl FnOnce(Bench) + 'static) {
        let start = draft.clone();
        self.follow(
            f,
            move |e| self.sketch.set(Sketch::Wire(One::from(self.tied(&start, false, self.spot_of(e))))),
            move |e, moved| {
                let now = self.tied(&draft, false, self.spot_of(e));
                self.sketch.set(Sketch::None);
                self.show_hook(None);
                if !moved {
                    tapped(self);
                    return;
                }
                let Some(w) = untrack(|| self.wire(&now)).filter(|_| e.type_() != "pointercancel") else { return };
                // Thả ngay trong món vừa kéo ra là đổi ý.
                let home = now.from.as_ref().filter(|_| now.to.is_none()).and_then(|id| self.peek(id));
                let back = home.is_some_and(|t| !t.is_link() && t.bounds().holds(&Rect::point(w.tip)));
                if !back && (w.tip.x - w.tail.x).hypot(w.tip.y - w.tail.y) > SHORT {
                    self.put(vec![now.item], false);
                }
            },
        );
    }

    /// Kéo một đầu của mũi tên đang chọn sang chỗ khác.
    pub fn retie(self, f: Finger, link: Thing, tail: bool) {
        let id = link.id.clone();
        self.follow(
            f,
            move |e| self.hold(self.tied(&link, tail, self.spot_of(e))),
            move |_, moved| {
                self.show_hook(None);
                self.held.set_value(HashSet::new());
                if moved {
                    self.rehome(|t| t.id == id);
                    self.commit([id], vec![], |_, _| {});
                }
            },
        );
    }

    /// Những thứ này sắp mất: mũi tên nào bám vào chúng thì buông ra và đứng lại đúng chỗ đang thấy. Trả về những mũi tên
    /// vừa buông.
    pub fn let_loose(self, gone: &HashSet<Id>) -> Vec<Id> {
        let get = |id: &str| self.peek(id);
        let next: Vec<Thing> = self
            .peek_all()
            .iter()
            .filter(|t| t.is_link() && !gone.contains(&t.id))
            .filter_map(|t| loosen(t, &get, |id| gone.contains(id)))
            .map(|item| Thing { item, task: None })
            .collect();
        let ids = next.iter().map(|t| t.id.clone()).collect();
        if !next.is_empty() {
            self.show_all(next);
        }
        ids
    }
}
