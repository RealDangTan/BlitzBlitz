//! Vẽ bằng tay: nét bút và tẩy. Phần theo ngón tay nằm ở `gesture`.

use super::bench::Bench;
use super::gesture::{Finger, at};
use super::state::Sketch;
use crate::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

impl Bench {
    pub fn ink(self, f: Finger) {
        self.flush();
        let o = self.options.get_untracked();
        let wide = o.pen == "marker";
        let thick = if wide { o.thick * 4.0 } else { o.thick };
        let fade = if wide { 0.38 } else { 1.0 };
        self.picked.set(vec![]);
        self.picking.set(false);
        let points = Rc::new(RefCell::new(vec![self.spot(f.x, f.y)]));
        let line = points.clone();
        let go = move |e: &ev::PointerEvent| {
            let p = self.spot_of(e);
            if line.borrow().last() != Some(&p) {
                line.borrow_mut().push(p);
            }
            self.sketch.set(Sketch::Ink { d: stroke_path(&line.borrow()), ink: o.pen_ink.into(), thick, fade });
        };
        self.follow(f, go, move |e, _| {
            self.sketch.set(Sketch::None);
            // Chạm một cái là một dấu chấm, trừ khi hệ thống cắt ngang cú chạm đó.
            if e.type_() == "pointercancel" && points.borrow().len() < 2 {
                return;
            }
            let Some((path, r)) = stroke(&points.borrow()) else { return };
            let look = if wide { "marker" } else { "" };
            let top = self.peek_all().last().map_or(0.0, |t| t.z + 1.0);
            let item = BoardItem { w: r.w, h: r.h, z: top, path, look: look.into(), ink: o.pen_ink.into(), size: thick, ..self.fresh(ItemKind::Ink, r.x, r.y) };
            let id = item.id.clone();
            self.show_as(Thing { item, task: None });
            self.rehome(|t| t.id == id);
            self.commit([id], vec![], |_, _| {});
        });
    }

    /// Tẩy: đi qua nét vẽ hay mũi tên nào thì xóa cái đó. Cả lần tẩy là một bước.
    pub fn rub(self, f: Finger) {
        self.flush();
        // Mọi món đã đổi trong lần tẩy: thứ bị xóa, và mũi tên từng bám vào nó.
        let gone: Rc<RefCell<Vec<Id>>> = Rc::default();
        let last = Rc::new(Cell::new((f.x, f.y)));
        let wipe = {
            let gone = gone.clone();
            move |x: f64, y: f64| {
                // Đưa tay nhanh thì con trỏ nhảy cách quãng, nên dò cả đoạn ở giữa.
                let (x0, y0) = last.replace((x, y));
                let steps = ((x - x0).hypot(y - y0) / 6.0).ceil().max(1.0);
                for i in 1..=steps as usize {
                    let k = i as f64 / steps;
                    let hit = self.under(x0 + (x - x0) * k, y0 + (y - y0) * k);
                    if let Some(t) = hit.filter(|t| matches!(t.what(), What::Path | What::Link)) {
                        let ids: Vec<Id> = self.let_loose(&HashSet::from([t.id.clone()])).into_iter().chain([t.id.clone()]).collect();
                        self.hide([t.id.clone()]);
                        self.held.update_value(|h| h.extend(ids.iter().cloned()));
                        gone.borrow_mut().extend(ids);
                    }
                }
            }
        };
        wipe(f.x, f.y);
        self.follow(
            f,
            move |e| {
                let (x, y) = at(e);
                wipe(x, y);
            },
            move |_, _| {
                self.held.set_value(HashSet::new());
                self.commit(gone.take(), vec![], |_, _| {});
            },
        );
    }
}
