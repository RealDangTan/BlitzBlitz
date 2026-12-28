//! Vẽ bằng tay: nét bút và tẩy. Phần theo ngón tay nằm ở `gesture`.

use super::bench::Bench;
use super::gesture::{Finger, at};
use super::state::Sketch;
use crate::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use wasm_bindgen::JsValue;

/// Chỗ của một tin con trỏ trên màn hình, giữ cả phần lẻ. `client_x` bỏ phần lẻ, nên nét đưa chậm hiện thành bậc thang.
fn fine(e: &JsValue) -> Option<(f64, f64)> {
    let read = |name: &str| js_sys::Reflect::get(e, &name.into()).ok()?.as_f64();
    Some((read("clientX")?, read("clientY")?))
}

/// Mọi chỗ bút đã đi qua tính tới tin này. Trang bận một nhịp thì trình duyệt gộp nhiều điểm vào một tin; chỉ lấy điểm cuối
/// thì chỗ đó của nét thành một đoạn thẳng. Trang không chạy qua https thì không hỏi được, khi đó lấy điểm cuối.
fn passed(e: &ev::PointerEvent) -> Vec<(f64, f64)> {
    let asks = js_sys::Reflect::get(e, &"getCoalescedEvents".into()).is_ok_and(|f| f.is_function());
    let all: Vec<_> = if asks { e.get_coalesced_events().iter().filter_map(|e| fine(&e)).collect() } else { vec![] };
    if all.is_empty() { vec![fine(e).unwrap_or_else(|| at(e))] } else { all }
}

impl Bench {
    /// Thêm vào nét những chỗ bút vừa đi qua, bỏ những chỗ sát nhau tới mức mắt không thấy khác.
    fn trail(self, line: &mut Vec<Spot>, e: &ev::PointerEvent) {
        let Some((o, k)) = self.corner() else { return };
        // Làm tròn tới một phần tư, để nét mịn mà chữ số ghi lại vẫn ngắn.
        let snap = |v: f64| near(v / k * 4.0) / 4.0;
        for (x, y) in passed(e) {
            let p = Spot { x: snap(x - o.x), y: snap(y - o.y) };
            if line.last().is_none_or(|q| (p.x - q.x).hypot(p.y - q.y) * k >= 1.0) {
                line.push(p);
            }
        }
    }

    /// Lúc đang vẽ thì trang chỉ lo nét này: phần lưu đã có `commit_ink` xếp sang lúc bút nghỉ.
    pub fn ink(self, f: Finger) {
        self.start_ink();
        let o = self.options.get_untracked();
        let wide = o.pen == "marker";
        let thick = if wide { o.thick * 4.0 } else { o.thick };
        let fade = if wide { 0.38 } else { 1.0 };
        // Mọi món đều nghe tin này, nên chỉ báo khi có đổi.
        if !self.picked.with_untracked(Vec::is_empty) {
            self.picked.set(vec![]);
        }
        self.shut_cards();
        let (ink, dry) = (o.pen_ink.clone(), o.pen_ink);
        let points = Rc::new(RefCell::new(vec![self.spot(f.x, f.y)]));
        let line = points.clone();
        let go = move |e: &ev::PointerEvent| {
            self.trail(&mut line.borrow_mut(), e);
            self.sketch.set(Sketch::Ink { d: stroke_path(&line.borrow()), ink: ink.clone(), thick, fade });
        };
        self.follow(f, go, move |e, _| {
            self.sketch.set(Sketch::None);
            self.dry_soon();
            // Chạm một cái là một dấu chấm, trừ khi hệ thống cắt ngang cú chạm đó.
            if e.type_() == "pointercancel" && points.borrow().len() < 2 {
                return;
            }
            let Some((path, r)) = stroke(&points.borrow()) else { return };
            let look = if wide { "marker" } else { "" };
            self.commit_ink(BoardItem { w: r.w, h: r.h, path, look: look.into(), ink: dry, size: thick, ..self.fresh(ItemKind::Ink, r.x, r.y) });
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
