//! Chuột và ngón tay trên canvas: dời, chụm, kéo món ở khay ra, kéo và kéo cỡ những thứ đang có.
//! Đang kéo thì chỉ đổi bản tạm; thả tay mới gửi đi, nên một lần kéo là một lần Hoàn tác.

use super::scene::photo_tall;
use crate::plan::{Xy, sheet};
use crate::prelude::*;
use blitz_core::Spot;
use kit::geo::{Camera, Rect, wheel_zoom};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Ngón tay vuốt ngay trên một thứ là dời canvas. Chạm giữ chừng này rồi mới kéo được chính nó.
const HOLD: f64 = 160.0;
/// Nhích ít hơn chừng này thì vẫn là một cú bấm.
const NUDGE: f64 = 6.0;
/// Kéo tới cách mép chừng này thì canvas tự dời theo.
const RIM: f64 = 36.0;

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// Bốn món của khay.
    Habit,
    Section,
    Note,
    Photo,
    /// Những thứ đang nằm trên canvas.
    Bubble(Id),
    Group(Id),
    Item(Id),
    /// Tay nắm đổi cỡ của ghi chú hoặc ảnh.
    Size(Id),
}

impl What {
    fn is_new(&self) -> bool {
        matches!(self, What::Habit | What::Section | What::Note | What::Photo)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Chưa nhích đủ xa, còn có thể là một cú bấm.
    Still,
    Canvas,
    Thing,
}

/// Một lần nhấn có thể thành một lần kéo.
#[derive(Clone, Debug)]
pub struct Grip {
    id: i32,
    /// Trống thì chỉ dời được canvas.
    what: Option<What>,
    way: Way,
    /// Nơi nhấn xuống và nơi con trỏ đang ở, theo cửa sổ.
    from: Xy,
    now: Xy,
    /// Điểm nhấn trên canvas, và khung của thứ được kéo.
    spot: Xy,
    rect: Rect,
    since: f64,
    touch: bool,
    /// Món từ khay đã ra khỏi khay.
    out: bool,
}

fn point(e: &ev::PointerEvent) -> Xy {
    (f64::from(e.client_x()), f64::from(e.client_y()))
}

fn far(a: Xy, b: Xy) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl State {
    fn within(self, el: Option<web_sys::HtmlElement>, (x, y): Xy) -> Xy {
        let Some(el) = el else { return (x, y) };
        let (r, k) = (el.get_bounding_client_rect(), self.scale());
        ((x - r.left()) / k, (y - r.top()) / k)
    }

    /// Cả màn đang bị phóng bao nhiêu lần.
    pub(crate) fn scale(self) -> f64 {
        self.main.get_untracked().map_or(1.0, |m| zoom_of(&m))
    }

    /// Chỗ trong khung màn.
    pub(crate) fn spot(self, client: Xy) -> Xy {
        self.within(self.main.get_untracked(), client)
    }

    /// Chỗ trong khung nhìn của canvas.
    fn seen(self, client: Xy) -> Spot {
        let (x, y) = self.within(self.view.get_untracked().map(Into::into), client);
        Spot { x, y }
    }

    /// Chỗ trên mặt canvas. Không làm tròn, để thứ đang kéo dính vào con trỏ ở mọi mức phóng.
    fn at(self, client: Xy) -> Xy {
        let (p, c) = (self.seen(client), self.camera.get_untracked());
        ((p.x - c.pan.x) / c.zoom * 100.0, (p.y - c.pan.y) / c.zoom * 100.0)
    }

    // ---- Nhấn xuống

    /// Gọi ở pha đầu của `pointerdown`, trước mọi thứ trên canvas. Ngón thứ hai chạm xuống là để chụm: bỏ dở lần kéo và
    /// lần giữ đang có.
    pub(crate) fn finger(self, e: &ev::PointerEvent) {
        if e.pointer_type() != "touch" {
            self.pinched.set_value(false);
            return;
        }
        let (id, p) = (e.pointer_id(), point(e));
        let count = self.fingers.try_update_value(|f| {
            // Ngón đầu tiên chạm xuống thì không còn ngón nào khác, kể cả ngón mà trình duyệt quên báo đã nhấc.
            f.retain(|f| f.0 != id && !e.is_primary());
            f.push((id, p));
            f.len()
        });
        self.pinched.set_value(count > Some(1));
        if count > Some(1) {
            e.stop_propagation();
            self.let_go();
            self.pinch();
        }
    }

    /// Nhấn vào nền canvas. Thứ nằm trên canvas tự gọi [`State::grab`].
    pub(crate) fn ground(self, e: &ev::PointerEvent) {
        // Bong bóng chỉ nhận trong hình tròn, tức là trên nút của nó. Góc vuông quanh hình tròn vẫn là nền.
        if closest(e, "button,[data-move],[data-keep]").is_none() {
            self.grab(e, None);
        }
    }

    /// Gọi trong `on:pointerdown`. Nút phải và nút giữa của chuột luôn dời canvas.
    pub(crate) fn grab(self, e: &ev::PointerEvent, what: Option<What>) {
        let (wheel, right) = (e.button() == 1, e.button() == 2);
        if !wheel && (!matches!(e.button(), 0 | 2) || closest(e, "input,textarea,[data-fixed]").is_some()) {
            return;
        }
        if wheel {
            e.prevent_default();
        }
        self.let_go();
        let what = what.filter(|_| !wheel && !right);
        let new = what.as_ref().is_some_and(What::is_new);
        if new {
            self.palm.set(false);
        }
        let rect = match &what {
            Some(What::Bubble(id)) => self.plan.with_untracked(|p| p.ball(id)),
            Some(What::Group(id)) => self.plan.with_untracked(|p| p.group(id)),
            Some(What::Item(id) | What::Size(id)) => self.box_of(id),
            _ => None,
        };
        let from = point(e);
        self.grip.set_value(Some(Grip {
            id: e.pointer_id(),
            what,
            way: Way::Still,
            from,
            now: from,
            spot: self.at(from),
            rect: rect.unwrap_or_default(),
            since: e.time_stamp(),
            touch: !new && e.pointer_type() == "touch",
            out: !new,
        }));
        self.hand.set_value(Some(Drag::start(move |e| self.pulled(&e), move |e| self.dropped(&e))));
    }

    /// Khung thật của ghi chú hoặc ảnh: ghi chú chưa ai kéo cỡ thì dài theo chữ.
    fn box_of(self, id: &str) -> Option<Rect> {
        let r = self.plan.with_untracked(|p| p.items.get(id).copied())?;
        let el = self.world.get_untracked().and_then(|w| w.query_selector(&format!("[data-thing=\"{id}\"]")).ok().flatten());
        let el = el.and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
        Some(el.map_or(r, |el| Rect { w: f64::from(el.offset_width()), h: f64::from(el.offset_height()), ..r }))
    }

    /// Thôi kéo và trả mọi thứ về chỗ cũ.
    pub(crate) fn let_go(self) {
        if let Some(hand) = self.hand.try_update_value(Option::take).flatten() {
            hand.stop();
        }
        self.grip.set_value(None);
        self.drag.set(None);
        self.landed();
    }

    /// Bỏ bản tạm của lần kéo vừa xong, khi chỗ mới đã lưu hoặc không lưu được.
    pub(crate) fn landed(self) {
        if self.drag.with_untracked(Option::is_some) {
            return;
        }
        if self.lift.with_untracked(Option::is_some) {
            self.lift.set(None);
        }
        if self.over.with_untracked(Option::is_some) {
            self.over.set(None);
        }
        if self.size.with_untracked(Option::is_some) {
            self.size.set(None);
        }
    }

    /// Lần nhấn này đã thành kéo hoặc chụm, nên không được tính là giữ để ghi hay giữ để mở menu.
    pub(crate) fn busy(self) -> bool {
        self.pinched.get_value() || self.grip.with_value(|g| g.as_ref().is_some_and(|g| g.way != Way::Still))
    }

    // ---- Kéo

    fn pulled(self, e: &ev::PointerEvent) {
        let Some(mut g) = self.grip.get_value().filter(|g| g.id == e.pointer_id()) else { return };
        g.now = point(e);
        if g.way == Way::Still {
            if far(g.now, g.from) < NUDGE {
                return;
            }
            let quick = g.touch && !matches!(g.what, Some(What::Size(_))) && e.time_stamp() - g.since < HOLD;
            g.way = if g.what.is_some() && !quick { Way::Thing } else { Way::Canvas };
            self.menu.set(None);
            self.hover_item.set(None);
            self.steer();
            if g.way == Way::Canvas {
                g.from = g.now;
            }
        }
        e.prevent_default();
        self.follow(&mut g);
        if g.way == Way::Thing && self.drag.with_untracked(Option::is_none) {
            self.lift.set(g.what.clone().filter(|w| !w.is_new()));
            self.drag.set(g.what.clone());
            self.grip.set_value(Some(g));
            self.creep();
        } else {
            self.grip.set_value(Some(g));
        }
    }

    /// Đặt thứ đang kéo dưới con trỏ, và tìm section nằm bên dưới.
    fn follow(self, g: &mut Grip) {
        if g.way == Way::Canvas {
            // Cộng dồn từng đoạn, nên vừa kéo vừa lăn bánh lăn để phóng to vẫn đúng.
            let (k, c) = (self.scale(), self.camera.get_untracked());
            let pan = Spot { x: c.pan.x + (g.now.0 - g.from.0) / k, y: c.pan.y + (g.now.1 - g.from.1) / k };
            g.from = g.now;
            self.look(Camera { pan, ..c });
            return;
        }
        g.out |= !self.on_tray(g.now);
        let (at, by) = (self.at(g.now), self.gone(g));
        match &g.what {
            Some(What::Size(id)) => {
                let (w, h) = self.sized(id, &g.rect, by);
                self.size.set(Some((id.clone(), w, h)));
                return;
            }
            Some(what) if what.is_new() => self.pull.set(self.spot(g.now)),
            _ => self.pull.set(by),
        }
        let found = self.plan.with_untracked(|p| match &g.what {
            Some(What::Habit) => p.nearest(at, "").map(|(id, _)| id.to_owned()),
            Some(What::Bubble(id)) => {
                let home = self.bubble(id).map(|b| b.group);
                p.nearest(at, id).filter(|(to, d)| *d < 30.0 && home.as_deref() != Some(*to)).map(|(to, _)| to.to_owned())
            }
            _ => None,
        });
        if self.over.with_untracked(|o| *o != found) {
            self.over.set(found);
        }
    }

    /// Thứ đang kéo đã đi bao xa trên canvas, kể cả phần canvas tự dời. Không ra khỏi mặt canvas.
    fn gone(self, g: &Grip) -> Xy {
        let at = self.at(g.now);
        let by = (at.0 - g.spot.0, at.1 - g.spot.1);
        if matches!(g.what, Some(What::Size(_))) { by } else { self.plan.with_untracked(|p| p.stay(&g.rect, by)) }
    }

    /// Cỡ mới khi tay nắm đã đi `by`. Ảnh giữ đúng tỉ lệ.
    fn sized(self, id: &str, r: &Rect, by: Xy) -> (f64, f64) {
        let wide = self.plan.with_untracked(|p| sheet(p.size)).r();
        let ratio = self.scene.with_untracked(|s| s.things.iter().find(|t| t.id == id && !t.note).map(|t| self.ratio(t)));
        let near = |v: f64, low: f64, high: f64| v.clamp(low, high).round();
        match ratio {
            Some(ratio) => {
                let grown = 1.0 + (by.0 * r.w + by.1 * r.h) / (r.w * r.w + r.h * r.h);
                let w = near(r.w * grown, 96.0, 900.0_f64.min(wide - 14.0 - r.x).max(96.0));
                (w, photo_tall(w, ratio))
            }
            None => (near(r.w + by.0, 96.0, (wide - 14.0 - r.x).max(96.0)), near(r.h + by.1, 64.0, 1600.0)),
        }
    }

    /// Con trỏ có đang ở trên khay công cụ không.
    fn on_tray(self, client: Xy) -> bool {
        let ((x, y), w) = (self.spot(client), self.w.get_untracked());
        let (tall, half) = if self.phone { (84.0, w) } else { (104.0, super::top::tray_wide(w) / 2.0) };
        y > self.h.get_untracked() - tall && (x - w / 2.0).abs() < half
    }

    /// Kéo một thứ tới sát mép khung nhìn thì canvas tự dời theo, càng sát càng nhanh.
    fn creep(self) {
        request_animation_frame(move || {
            let Some(mut g) = self.grip.try_get_value().flatten().filter(|g| g.way == Way::Thing) else { return };
            let ((w, h), p) = (self.room.get_untracked(), self.seen(g.now));
            let push = |v: f64, end: f64| {
                let deep = (RIM - v).max(0.0) - (v - end + RIM).max(0.0);
                (deep / RIM).clamp(-1.0, 1.0) * 11.0
            };
            let (dx, dy) = (push(p.x, w), push(p.y, if self.phone { h - 84.0 } else { h }));
            if g.out && (dx != 0.0 || dy != 0.0) {
                let c = self.camera.get_untracked();
                self.look(Camera { pan: Spot { x: c.pan.x + dx, y: c.pan.y + dy }, ..c });
                self.follow(&mut g);
            }
            self.creep();
        });
    }

    // ---- Thả

    /// Trình duyệt vẫn gửi một cú bấm ngay sau khi thả; cú đó không tính.
    fn skip_click(self) {
        self.skip.set_value(true);
        set_timeout(
            move || {
                self.skip.try_set_value(false);
            },
            std::time::Duration::ZERO,
        );
    }

    fn dropped(self, e: &ev::PointerEvent) {
        let Some(g) = self.grip.get_value() else { return };
        let (over, by) = (self.over.get_untracked(), self.gone(&g));
        self.hand.set_value(None);
        self.grip.set_value(None);
        self.drag.set(None);
        let stopped = e.type_() == "pointercancel";
        if g.way != Way::Thing || stopped {
            self.landed();
        }
        match g.way {
            Way::Still => {
                if g.what.is_none() && e.button() == 0 && !stopped && !self.palm.get_untracked() {
                    self.rest_all();
                }
                return;
            }
            Way::Canvas => return self.skip_click(),
            Way::Thing => self.skip_click(),
        }
        let Some(what) = g.what.filter(|_| !stopped) else { return };
        let ((x, y), at) = (self.spot(g.now), self.at(g.now));
        let off = x < 0.0 || y < 0.0 || x > self.w.get_untracked() || y > self.h.get_untracked();
        if what.is_new() && (off || self.on_tray(g.now) || self.seen(g.now).y < 0.0) {
            return self.landed();
        }
        match what {
            What::Habit => self.new_habit(over, Some(at)),
            What::Section => self.new_section(Some(at)),
            What::Note => self.new_note(Some(at)),
            What::Photo => self.new_photos(Some(at)),
            What::Bubble(id) => self.place_habit(id, over, by),
            What::Group(id) => self.place_section(id, by),
            What::Item(id) => self.place_item(id, by, g.rect),
            What::Size(id) => {
                let (w, h) = self.sized(&id, &g.rect, by);
                self.resize_item(id, w, h);
            }
        }
        if self.over.with_untracked(Option::is_some) {
            self.over.set(None);
        }
    }

    /// Làm việc này, trừ khi cú bấm chỉ là phần cuối của một lần kéo.
    pub(crate) fn tap(self, f: impl FnOnce()) {
        if !self.skip.get_value() {
            f();
        }
    }

    /// Thôi sửa ghi chú, ảnh hay tên section đang mở.
    pub(crate) fn end_edits(self) {
        if self.edit_sec.with_untracked(Option::is_some) {
            self.end_section();
        }
        if self.edit_item.with_untracked(Option::is_some) {
            self.end_item();
        }
    }

    /// Bấm vào nền trống: thôi sửa, đóng menu và bảng chi tiết.
    fn rest_all(self) {
        self.menu.set(None);
        self.end_edits();
        if self.sel.with_untracked(Option::is_some) && self.form.with_untracked(Option::is_none) {
            self.close();
        }
    }

    /// Thứ này đang bị kéo đi bao xa, vì chính nó hoặc cả section của nó đang được kéo.
    pub(crate) fn carried(self, me: &What, group: Option<&str>) -> Option<Xy> {
        let on = self.lift.with(|l| match l {
            Some(What::Group(g)) => group == Some(g.as_str()) || matches!(me, What::Group(id) if id == g),
            l => l.as_ref() == Some(me),
        });
        on.then(|| self.pull.get())
    }

    // ---- Chụm và lăn

    /// Hai ngón: vừa dời vừa phóng, điểm giữa hai ngón đứng yên trên canvas.
    fn pinch(self) {
        let read = move || {
            self.fingers.with_value(|f| match f[..] {
                [(_, a), (_, b), ..] => Some((far(a, b).max(20.0), self.seen(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)))),
                _ => None,
            })
        };
        let Some((wide, mid)) = read() else { return };
        self.menu.set(None);
        self.steer();
        let from = self.camera.get_untracked();
        let go = move |_| {
            let Some((now, at)) = read() else { return };
            let c = Camera { pan: Spot { x: from.pan.x + at.x - mid.x, y: from.pan.y + at.y - mid.y }, ..from };
            let least = untrack(|| self.window()).least(self.plan.with_untracked(|p| p.size));
            self.look(c.zoomed((from.zoom * now / wide).clamp(least, 200.0), at));
        };
        self.hand.set_value(Some(Drag::start(go, move |_| self.skip_click())));
    }

    pub(crate) fn wheel(self, e: &web_sys::WheelEvent) {
        // Ô đang gõ dài hơn cỡ đã kéo thì tự cuộn.
        let area = closest(e, "textarea").filter(|t| t.scroll_height() > t.client_height() && !e.ctrl_key());
        if area.is_some() {
            return;
        }
        e.prevent_default();
        let (x, y) = wheel_step(e);
        if e.shift_key() || x.abs() > y.abs() {
            self.pan_by(-x - if e.shift_key() { y } else { 0.0 }, 0.0);
        } else {
            let zoom = self.camera.get_untracked().zoom * wheel_zoom(y, e.ctrl_key() || e.meta_key());
            self.zoom_at(zoom, self.seen((e.client_x().into(), e.client_y().into())));
        }
    }

    /// Thả chuột phải sau khi dời canvas thì trình duyệt vẫn đòi mở menu. Nền canvas thì không có menu nào.
    fn no_menu(self, e: &ev::MouseEvent) {
        let bare = closest(e, "[data-canvas]").is_some() && closest(e, "input,textarea").is_none();
        if bare || self.skip.get_value() {
            e.prevent_default();
        }
    }

    /// Theo dõi các ngón đang chạm và nghe bánh lăn, suốt lúc màn đang mở.
    pub(crate) fn feel(self) {
        let up = move |e: ev::PointerEvent| self.fingers.update_value(|f| f.retain(|f| f.0 != e.pointer_id()));
        let live = [
            window_event_listener(ev::pointermove, move |e| {
                self.fingers.update_value(|f| f.iter_mut().filter(|f| f.0 == e.pointer_id()).for_each(|f| f.1 = point(&e)));
            }),
            window_event_listener(ev::pointerup, up),
            window_event_listener(ev::pointercancel, up),
            window_event_listener(ev::contextmenu, move |e| self.no_menu(&e)),
        ];
        on_cleanup(move || {
            live.into_iter().for_each(WindowListenerHandle::remove);
            self.fingers.set_value(vec![]);
        });
        // Chỗ mới về tới canvas trước khi lần ghi trả lời. Không bỏ bản tạm ngay lúc đó thì thứ vừa thả bị cộng quãng
        // kéo hai lần, văng đi một nhịp rồi mới về.
        Effect::new(move |_| {
            self.plan.track();
            self.landed();
        });
        // Bánh lăn phải tự gắn: trình duyệt chỉ cho chặn phóng cả trang khi khai rõ là không thụ động.
        Effect::new(move |_| {
            let Some(view) = self.view.get() else { return };
            let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |e| self.wheel(&e));
            let how = web_sys::AddEventListenerOptions::new();
            how.set_passive(false);
            let _ = view.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &how);
            // Sống cùng khung nhìn: khung mất thì trình duyệt bỏ luôn.
            wheel.forget();
        });
    }
}
