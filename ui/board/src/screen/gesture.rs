//! Chuột và ngón tay trên mặt vẽ. Đang kéo thì chỉ đổi bản tạm; thả tay mới gửi đi, nên một lần kéo là một bước.

use super::bench::{Bench, on_ui};
use super::ops::{changed, shift};
use super::palm;
use super::scene::One;
use super::state::{Fit, Side, Sketch, Tool};
use crate::dom::element;
use crate::prelude::*;
use crate::snap;
use std::cell::{Cell, OnceCell};
use std::collections::HashSet;
use std::rc::Rc;
use wasm_bindgen::JsCast;

/// Ngón tay hay chuột đang giữ một cử chỉ. `slack` là phải đi quá chừng này điểm ảnh mới tính là kéo.
#[derive(Clone, Copy)]
pub struct Finger {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub slack: f64,
}

/// Các tai nghe của cử chỉ đang chạy.
pub struct Watch(Vec<WindowListenerHandle>);

impl Watch {
    pub fn stop(self) {
        self.0.into_iter().for_each(WindowListenerHandle::remove);
    }
}

/// Giữ yên chừng này mili giây thì thay cho chuột phải.
const HOLD: u64 = 480;

pub fn at(e: &ev::PointerEvent) -> (f64, f64) {
    (e.client_x() as f64, e.client_y() as f64)
}

impl Bench {
    /// Theo một ngón tới khi thả. `end` nhận thêm: có thật sự kéo không.
    pub fn follow(self, f: Finger, go: impl Fn(&ev::PointerEvent) + 'static, end: impl FnOnce(&ev::PointerEvent, bool) + 'static) {
        self.moved.set_value(false);
        let go = Rc::new(go);
        let step = {
            let go = go.clone();
            move |e: ev::PointerEvent| {
                let (x, y) = at(&e);
                if e.pointer_id() != f.id || (!self.moved.get_value() && (x - f.x).hypot(y - f.y) < f.slack) {
                    return;
                }
                e.prevent_default();
                self.moved.set_value(true);
                go(&e);
            }
        };
        let done = move |e: ev::PointerEvent| {
            let moved = self.moved.get_value();
            if moved && e.type_() != "pointercancel" {
                go(&e);
            }
            self.rest();
            self.guides.set(vec![]);
            end(&e, moved);
        };
        self.watch(vec![f.id], step, done);
    }

    /// Nghe các ngón `ids` cho tới khi một ngón trong số đó nhấc lên hoặc bị hệ thống ngắt.
    fn watch(self, ids: Vec<i32>, go: impl Fn(ev::PointerEvent) + 'static, end: impl FnOnce(ev::PointerEvent) + 'static) {
        self.unwatch();
        let end = Rc::new(Cell::new(Some(end)));
        let up = Rc::new(move |e: ev::PointerEvent| {
            if ids.contains(&e.pointer_id()) {
                self.unwatch();
                if let Some(end) = end.take() {
                    end(e);
                }
            }
        });
        let off = up.clone();
        let live = vec![
            window_event_listener(ev::pointermove, go),
            window_event_listener(ev::pointerup, move |e| up(e)),
            window_event_listener(ev::pointercancel, move |e| off(e)),
        ];
        self.drag.set_value(Some(Watch(live)));
    }

    /// Lần `click` ngay sau khi thả không phải là một lần bấm, nên đợi nó qua rồi mới bỏ dấu đã kéo.
    pub fn rest(self) {
        set_timeout(move || self.moved.set_value(false), std::time::Duration::ZERO);
    }

    pub fn down(self, e: ev::PointerEvent) {
        // Dời mặt vẽ thì bắt đầu từ trên khung chọn cũng được.
        let pan = matches!(e.button(), 1 | 2);
        let on_grip = || element(e.target()).and_then(|t| t.closest("[data-grip],[data-port]").ok().flatten()).is_some();
        let off = if pan { on_ui(&e, "") && !on_grip() } else { on_ui(&e, ",button") };
        if off {
            // Bấm nút hay menu là đã ngừng viết, và nút đó có thể cần tới các nét vừa viết.
            self.dry();
            return;
        }
        let (x, y) = at(&e);
        let kind = e.pointer_type();
        if self.touch {
            self.never_mind("hold");
            let count = if kind == "pen" {
                self.meet_pen();
                1
            } else {
                palm::join(e.pointer_id(), x, y)
            };
            if count > 1 {
                self.drop_drag();
                if count == 2 {
                    self.pinch();
                }
                return;
            }
        }
        if self.lifted.with_untracked(Option::is_some) {
            self.drop_drag();
            return;
        }
        self.end_naming();
        let tool = self.tool.get_untracked();
        // Đang "Chỉ vẽ bằng bút" thì ngón tay cầm công cụ nào cũng là để dời mặt vẽ. Chạm một cái vẫn đặt được ghi chú.
        let steer = kind == "touch" && tool != Tool::Select && self.app.local.with_untracked(|l| l.pen_only == Some(true));
        let hand = self.hand.get_untracked() || steer;
        let slack = match (self.touch, tool) {
            _ if e.button() == 2 => 4.0,
            (_, Tool::Note | Tool::Shape | Tool::Text) if !hand => 8.0,
            (false, _) => 0.0,
            (_, Tool::Pen) if !hand => 2.0,
            _ => 7.0,
        };
        let finger = Finger { id: e.pointer_id(), x, y, slack };
        if pan || (e.button() == 0 && hand) {
            // Bấm chuột phải mà không kéo thì vẫn mở menu.
            if e.button() != 2 && !steer {
                e.prevent_default();
            }
            self.drag_ground(finger);
            return;
        }
        if e.button() != 0 {
            return;
        }
        self.shut_card();
        match tool {
            Tool::Arrow => self.pull(finger),
            Tool::Pen if self.options.with_untracked(|o| o.pen == "eraser") => self.rub(finger),
            Tool::Pen => self.ink(finger),
            Tool::Select if self.touch => self.press_touch(finger),
            Tool::Select => self.press(finger, e.shift_key()),
            Tool::Note | Tool::Shape | Tool::Text => self.stretch(finger, tool),
            Tool::Stamp => self.dab(finger),
            Tool::Image | Tool::Task => {}
        }
    }

    // ---- Hút thẳng hàng

    /// Khung của những món đang nhìn thấy, trừ `but`, để món đang kéo canh theo. Nét vẽ tay thì không ai canh theo.
    pub fn others(self, but: &HashSet<Id>) -> Vec<Rect> {
        let (cam, s) = (self.camera.get_untracked(), self.size.get_untracked());
        let view = Rect { x: 0.0, y: 0.0, w: s.w, h: s.h };
        let solid = |t: &One| !matches!(t.what(), What::Link | What::Path) && !but.contains(&t.id);
        self.peek_all().iter().filter(|t| solid(t)).map(|t| t.bounds()).filter(|r| view.touches(&r.seen(&cam))).collect()
    }

    /// Phải dời `r` thêm bao nhiêu để nó thẳng hàng với món ở gần. Giữ Ctrl thì không hút.
    pub fn tug(self, r: &Rect, others: &[Rect], by: &str, e: &ev::PointerEvent) -> (f64, f64) {
        if e.ctrl_key() || e.meta_key() {
            return (0.0, 0.0);
        }
        snap::pull(r, others, self.reach(if self.touch { 9.0 } else { 6.0 }), by)
    }

    /// Hiện các đường canh của món đang đứng ở `r`.
    pub fn line_up(self, r: &Rect, others: &[Rect], by: &str, e: &ev::PointerEvent) {
        let now = if e.ctrl_key() || e.meta_key() { vec![] } else { snap::guides(r, others, by) };
        if self.guides.with_untracked(|old| *old != now) {
            self.guides.set(now);
        }
    }

    /// Món đang dời, sau khi hút vào chỗ thẳng hàng.
    pub fn snapped(self, t: &Thing, others: &[Rect], e: &ev::PointerEvent) -> Thing {
        let (x, y) = self.tug(&t.bounds(), others, snap::ALL, e);
        let now = changed(t, |i| shift(i, x, y));
        self.line_up(&now.bounds(), others, snap::ALL, e);
        now
    }

    // ---- Kéo mặt vẽ

    /// Cộng dồn từng đoạn, nên vừa kéo vừa lăn bánh lăn để phóng to vẫn đúng.
    fn ground_mover(self, f: Finger) -> impl Fn(&ev::PointerEvent) + 'static {
        let last = Cell::new((f.x, f.y));
        let k = self.view.get_untracked().map_or(1.0, |v| self.scale(v.unchecked_ref()));
        move |e| {
            let (x, y) = at(e);
            let (x0, y0) = last.replace((x, y));
            self.pan_by((x - x0) / k, (y - y0) / k);
        }
    }

    fn drag_ground(self, f: Finger) {
        let pan = self.ground_mover(f);
        let go = move |e: &ev::PointerEvent| {
            if !self.panning.get_untracked() {
                self.panning.set(true);
            }
            pan(e);
        };
        self.follow(f, go, move |_, _| self.panning.set(false));
    }

    /// Hai ngón: vừa kéo vừa phóng to, điểm giữa hai ngón đứng yên trên board.
    fn pinch(self) {
        let read = move || {
            palm::fingers(|f| match *f {
                [(_, ax, ay), (_, bx, by)] => {
                    let mid = self.in_view((ax + bx) / 2.0, (ay + by) / 2.0);
                    Some(((ax - bx).hypot(ay - by).max(20.0), mid))
                }
                _ => None,
            })
        };
        let Some((wide, mid)) = read() else { return };
        let from = self.camera.get_untracked();
        self.moved.set_value(true);
        self.fit.set(Fit::Free);
        let go = move |_: ev::PointerEvent| {
            let Some((now, at)) = read() else { return };
            let zoom = near(from.zoom * now / wide).clamp(20.0, 200.0);
            let k = zoom / from.zoom;
            self.camera.set(Camera { zoom, pan: Spot { x: at.x - (mid.x - from.pan.x) * k, y: at.y - (mid.y - from.pan.y) * k } });
        };
        let ids = palm::fingers(|f| f.iter().map(|f| f.0).collect());
        self.watch(ids, go, move |_| self.rest());
    }

    /// Bánh lăn phóng to quanh con trỏ. Giữ Shift, hoặc vuốt ngang trên bàn rê, thì dời ngang.
    pub fn wheel(self, e: ev::WheelEvent) {
        // Bảng Task nằm trên mặt vẽ thì tự cuộn nội dung của nó.
        if on_card(&e) {
            return;
        }
        e.prevent_default();
        let (x, y) = wheel_step(&e);
        if e.shift_key() || x.abs() > y.abs() {
            self.pan_by(-x - if e.shift_key() { y } else { 0.0 }, 0.0);
        } else {
            let zoom = self.camera.get_untracked().zoom * wheel_zoom(y, e.ctrl_key() || e.meta_key());
            self.zoom_to(zoom, Some(self.in_view(e.client_x() as f64, e.client_y() as f64)));
        }
    }

    // ---- Chọn và kéo món

    fn press(self, f: Finger, shift: bool) {
        self.flush();
        let Some(t) = self.under(f.x, f.y) else {
            let had = if shift { self.picked.get_untracked() } else { vec![] };
            self.sweep(f, had, None);
            return;
        };
        let picked = self.picked.get_untracked();
        if shift {
            self.pick(toggled(picked, &t.id));
            return;
        }
        if self.is_cropping() && picked.contains(&t.id) {
            self.slide(f, t);
            return;
        }
        let group = if picked.len() > 1 && picked.contains(&t.id) { picked } else { vec![t.id.clone()] };
        self.pick(group.clone());
        // Mũi tên đã bám cả hai đầu thì đứng yên, trừ khi đang kéo cả nhóm.
        if group.len() > 1 || !t.is_tied() {
            let id = t.id.clone();
            self.drag_items(f, group, move |many| {
                if many {
                    self.pick(vec![id]);
                }
            });
        }
    }

    /// Kéo các món. Không kéo mà chỉ bấm thì gọi `tapped`, với giá trị "đang chọn nhiều món".
    ///
    /// Giữ Alt thì các món đứng yên, còn bản chép của chúng đi theo chuột. Nhấn hay nhả Alt giữa chừng đều được, thả chuột
    /// lúc nào thì tính theo lúc đó.
    fn drag_items(self, f: Finger, group: Vec<Id>, tapped: impl FnOnce(bool) + 'static) {
        let from = self.with_inside(&group);
        let pack = self.bundle(&group);
        let start = self.spot(f.x, f.y);
        let ids: HashSet<Id> = from.iter().map(|t| t.id.clone()).collect();
        let alone = Cell::new((self.touch && group.len() < 2).then(|| group.clone()));
        // Cả nhóm hút như một khối. Mũi tên thả tự do thì đi theo, không tự canh.
        let own: Vec<Rect> = group.iter().filter_map(|id| self.peek(id)).filter(|t| !t.is_link()).map(|t| t.bounds()).collect();
        let block = bound(own.iter().copied());
        let others = self.others(&ids);
        // Bản chép canh theo được cả bản gốc.
        let around = [others.clone(), own].concat();
        let twins: Rc<OnceCell<Vec<Thing>>> = Rc::default();
        let copying = Rc::new(Cell::new(false));
        let (made, copied, home) = (twins.clone(), copying.clone(), ids.clone());
        let go = move |e: &ev::PointerEvent| {
            let now = self.spot_of(e);
            self.never_mind("hold");
            if let Some(one) = alone.take() {
                self.pick(one);
            }
            let copy = e.alt_key() && !self.touch;
            let (list, others) = if copy { (made.get_or_init(|| self.twins(&pack, 0.0)), &around) } else { (&from, &others) };
            if copied.replace(copy) != copy {
                self.put_back();
                self.held.set_value(if copy { list.iter().map(|t| t.id.clone()).collect() } else { home.clone() });
            }
            let (mut x, mut y) = (now.x - start.x, now.y - start.y);
            if let Some(r) = block {
                let at = |x: f64, y: f64| Rect { x: r.x + x, y: r.y + y, ..r };
                let (dx, dy) = self.tug(&at(x, y), others, snap::ALL, e);
                (x, y) = (x + dx, y + dy);
                self.line_up(&at(x, y), others, snap::ALL, e);
            }
            self.show_all(list.iter().map(|t| changed(t, |i| shift(i, x, y))));
        };
        self.held.set_value(ids.clone());
        self.follow(f, go, move |_, moved| {
            self.held.set_value(HashSet::new());
            self.never_mind("hold");
            if !moved {
                tapped(group.len() > 1);
                return;
            }
            if let Some(made) = twins.get().filter(|_| copying.get()) {
                self.keep_twins(made);
                return;
            }
            self.rehome(|t| ids.contains(&t.id));
            self.commit(ids, vec![], |_, _| {});
            if let [one] = &group[..] {
                self.show(one);
            }
        });
    }

    /// Quét một khung để chọn. `still` chạy khi chỉ bấm mà không quét.
    fn sweep(self, f: Finger, had: Vec<Id>, still: Option<Box<dyn FnOnce()>>) {
        let from = self.spot(f.x, f.y);
        self.picked.set(vec![]);
        self.shut_cards();
        self.adding.set(false);
        self.follow(
            f,
            move |e| self.sketch.set(Sketch::Sweep(Rect::between(from, self.spot_of(e)))),
            move |e, moved| {
                self.sketch.set(Sketch::None);
                if !moved {
                    if let Some(still) = still {
                        still();
                    }
                    return;
                }
                let hit = swept(&self.peek_all(), &Rect::between(from, self.spot_of(e)));
                let mut all = had;
                all.extend(hit.into_iter().filter(|id| !all.contains(id)).collect::<Vec<_>>());
                self.pick(all);
            },
        );
    }

    /// Android: một ngón kéo món đang có dưới tay, hoặc kéo mặt vẽ; giữ yên thì mở menu, hoặc quét chọn.
    fn press_touch(self, f: Finger) {
        self.flush();
        let hit = self.under(f.x, f.y);
        if let Some(t) = hit.clone().filter(|t| self.is_cropping() && self.peek_sel().as_ref() == Some(&t.id)) {
            self.slide(f, t);
            return;
        }
        let item = hit.clone();
        self.later("hold", HOLD, move || {
            if self.moved.get_value() || self.drag.with_value(Option::is_none) {
                return;
            }
            self.stop_drag();
            self.held.set_value(HashSet::new());
            buzz();
            if item.is_some() {
                self.context(f.x, f.y);
                return;
            }
            let (p, m) = (self.spot(f.x, f.y), 1600.0 / self.camera.get_untracked().zoom);
            self.sweep(f, vec![], Some(Box::new(move || self.context(f.x, f.y))));
            self.sketch.set(Sketch::Sweep(Rect { x: p.x - m, y: p.y - m, w: 2.0 * m, h: 2.0 * m }));
        });
        let picked = self.picked.get_untracked();
        let loose = |t: &One| t.is_tied() || (matches!(t.what(), What::Link | What::Frame) && !picked.contains(&t.id));
        match hit {
            // Khung và mũi tên chưa chọn thì vẫn kéo mặt vẽ, vì trên điện thoại chúng thường nằm khắp màn.
            None => self.pan_or_tap(f, None),
            Some(t) if loose(&t) => self.pan_or_tap(f, Some(t.id.clone())),
            Some(t) => {
                let group = if picked.len() > 1 && picked.contains(&t.id) { picked } else { vec![t.id.clone()] };
                let id = t.id.clone();
                self.drag_items(f, group, move |_| self.touched(Some(id)));
            }
        }
    }

    fn pan_or_tap(self, f: Finger, id: Option<Id>) {
        let pan = self.ground_mover(f);
        self.follow(
            f,
            move |e| {
                self.never_mind("hold");
                pan(e);
            },
            move |_, moved| {
                self.never_mind("hold");
                if !moved {
                    self.touched(id);
                }
            },
        );
    }

    /// Chạm một món: chọn nó. Đang chọn thêm thì thêm hoặc bớt món đó.
    fn touched(self, id: Option<Id>) {
        let Some(id) = id else {
            self.let_go();
            return;
        };
        let picked = self.picked.get_untracked();
        if self.adding.get_untracked() || picked.len() > 1 {
            let next = toggled(picked, &id);
            let more = !next.is_empty();
            self.pick(next);
            self.adding.set(more);
            return;
        }
        self.pick(vec![id.clone()]);
        if self.peek(&id).is_some_and(|t| t.is_slot()) {
            self.open_side(Side::Image);
            return;
        }
        // Chờ xem có phải chạm hai lần để sửa chữ không rồi mới dời mặt vẽ.
        self.later("show", 340, move || {
            if self.peek_sel().as_ref() == Some(&id) && self.write.with_untracked(String::is_empty) {
                self.show(&id);
            }
        });
    }

    // ---- Khung quanh món đang chọn

    /// Kéo một góc hay một cạnh để đổi cỡ, kéo một chấm để nối mũi tên, hoặc kéo một đầu của mũi tên đang chọn.
    pub fn grip(self, e: ev::PointerEvent) {
        let target = element(e.target());
        let find = |css: &str| target.as_ref().and_then(|t| t.closest(&format!("[{css}]")).ok().flatten()).and_then(|t| t.get_attribute(css));
        let (corner, port) = (find("data-grip"), find("data-port"));
        let Some(t) = self.peek_sel().and_then(|id| self.peek(&id)).filter(|_| e.button() == 0) else { return };
        if corner.is_none() && port.is_none() {
            return;
        }
        e.prevent_default();
        e.stop_propagation();
        self.flush();
        let (x, y) = at(&e);
        let f = Finger { id: e.pointer_id(), x, y, slack: if self.touch || port.is_some() { 4.0 } else { 0.0 } };
        let p = self.spot(x, y);
        if let Some(side) = port {
            let id = t.id.clone();
            let a = match side.as_str() {
                "l" => Spot { x: 0.0, y: 0.5 },
                "r" => Spot { x: 1.0, y: 0.5 },
                _ => Spot { x: 0.5, y: 1.0 },
            };
            let draft = self.styled(Tool::Arrow, BoardItem { from: Some(id.clone()), a: Some(a), b: Some(p), ..self.fresh(ItemKind::Arrow, 0.0, 0.0) });
            self.pull_from(f, Thing { item: draft, task: None }, move |b| b.next(&id, side.chars().next().unwrap_or('b')));
            return;
        }
        let corner = corner.unwrap_or_default();
        if t.is_link() {
            self.retie(f, (*t).clone(), corner == "a");
            return;
        }
        let id = t.id.clone();
        let frame = t.what() == What::Frame;
        // Cạnh của ảnh chỉ để cắt. Góc thì bình thường đổi cỡ, giữ Ctrl hay đang ở chế độ cắt mới là cắt.
        let cuts = t.is_photo() && corner != "turn" && (corner.len() < 2 || e.ctrl_key() || e.meta_key() || self.is_cropping());
        let others = self.others(&HashSet::from([id.clone()]));
        let go = move |e: &ev::PointerEvent| {
            let q = self.spot_of(e);
            if corner == "turn" {
                self.hold(turned(&t, p, q, e.shift_key(), e.ctrl_key() || e.meta_key()));
                return;
            }
            let pull = spin(Spot { x: q.x - p.x, y: q.y - p.y }, Spot::default(), -t.turn());
            if cuts {
                self.hold(self.cut(&t, &corner, pull));
                return;
            }
            // Món đang nghiêng thì các cạnh của nó không thẳng hàng với ai được.
            if t.turn() != 0.0 {
                self.hold(self.reshaped(&t, &corner, pull.x, pull.y));
                return;
            }
            let (x, y) = snug(&t, &corner, pull, |r| self.tug(r, &others, &corner, e));
            let now = self.reshaped(&t, &corner, x, y);
            self.line_up(&now.rect(), &others, &corner, e);
            self.hold(now);
        };
        self.follow(f, go, move |_, moved| {
            self.held.set_value(HashSet::new());
            if moved {
                let mut ids = vec![id];
                if frame {
                    ids.extend(self.rehome(|_| true));
                }
                self.commit(ids, vec![], |_, _| {});
            }
        });
    }

    /// Món chữ sau khi kéo thì đo lại chữ, rồi giữ yên mép ở phía bên kia. `dx` và `dy` tính theo chiều của món, khi món
    /// đang nghiêng.
    fn reshaped(self, t: &Thing, grip: &str, dx: f64, dy: f64) -> Thing {
        let mut now = self.fit_text(resized(t, grip, dx, dy), f64::INFINITY);
        if now.what() == What::Text {
            let (r, (w, h)) = (t.rect(), now.size());
            now = changed(&now, |i| {
                i.x = if grip.contains('w') { r.r() - w } else { r.x };
                i.y = if grip.contains('n') { r.b() - h } else { r.y };
            });
        }
        anchored(t, &now)
    }

    // ---- Bấm

    /// Bấm hai lần: gõ chữ, cắt ảnh, hoặc mở Task của thẻ. Đang cầm Bút hay sticker thì đó là hai dấu chấm, hai cái sticker.
    pub fn twice(self, e: ev::MouseEvent) {
        if on_ui(&e, ",button") || matches!(self.tool.get_untracked(), Tool::Pen | Tool::Stamp) {
            return;
        }
        if let Some(t) = self.under_of(&e) {
            self.enter(&t);
        }
    }

    /// Vào sửa một món: gõ chữ, cắt ảnh, hoặc mở Task của thẻ. Trả về `false` khi món này không có gì để sửa.
    pub fn enter(self, t: &Thing) -> bool {
        if t.takes_words() {
            self.write_on(&t.id);
        } else if t.what() == What::Card {
            self.open_task(&t.id);
        } else if t.is_photo() {
            self.start_crop(&t.id);
        } else {
            return false;
        }
        true
    }

    /// Thả ảnh hoặc Task lên mặt vẽ.
    pub fn dropped(self, e: ev::DragEvent) {
        e.prevent_default();
        let (p, on) = (self.spot_of(&e), self.under_of(&e).map(|t| t.id.clone()));
        let dragged = self.dragged.try_update_value(Option::take).flatten();
        // Thả vào bảng Task thì không phải là đặt lên board.
        if on_card(&e) {
            return;
        }
        if let Some(item) = dragged {
            match &item.task {
                Some(task) => self.place_task(task, Some(p)),
                None if item.kind == ItemKind::Shape => self.add_shape(&item.look, Some(p)),
                None => self.picture(item, p, on),
            }
            return;
        }
        let files = crate::dom::dropped_files(&e);
        if files.is_empty() {
            return;
        }
        self.take_files(files, move |b, pics| {
            for (i, pic) in pics.into_iter().enumerate() {
                let by = i as f64 * 24.0;
                b.picture(pic, Spot { x: p.x + by, y: p.y + by }, on.clone().filter(|_| i == 0));
            }
        });
    }
}

/// Sự kiện này xảy ra trong bảng Task đang mở trên mặt vẽ.
fn on_card(e: &web_sys::Event) -> bool {
    element(e.target()).and_then(|t| t.closest("[data-task-open]").ok().flatten()).is_some()
}

fn toggled(mut list: Vec<Id>, id: &str) -> Vec<Id> {
    let had = list.len();
    list.retain(|x| x != id);
    if list.len() == had {
        list.push(id.to_owned());
    }
    list
}

/// Rung nhẹ một cái, để biết đã giữ đủ lâu, hay vừa dán xong một sticker.
pub fn buzz() {
    kit::view::buzz(&[12]);
}

/// Món nào nằm trong khung quét. Khung mood chỉ được chọn khi quét trọn cả khung, và khi đó đồ bên trong đi theo nó. Mũi
/// tên còn đầu thả tự do cũng phải quét trọn; mũi tên đã bám cả hai đầu thì tự đi theo hai món của nó.
fn swept(all: &[One], m: &Rect) -> Vec<Id> {
    let full: Vec<Id> = all.iter().filter(|t| t.what() == What::Frame && m.holds(&t.rect())).map(|t| t.id.clone()).collect();
    let inside = |t: &One| t.frame.as_ref().is_some_and(|f| full.contains(f));
    let get = |id: &str| all.iter().map(|t| &**t).find(|t| t.id == id);
    let hit = |t: &One| match t.what() {
        What::Frame => false,
        What::Link => !t.is_tied() && wire_of(t, &get).is_some_and(|w| m.holds(&w.span)),
        _ => m.touches(&t.bounds()),
    };
    let hit: Vec<Id> = all.iter().filter(|t| !inside(t) && hit(t)).map(|t| t.id.clone()).collect();
    full.iter().cloned().chain(hit).collect()
}

/// Cỡ nhỏ nhất của từng loại món.
pub fn least(what: What) -> (f64, f64) {
    match what {
        What::Note => (90.0, 60.0),
        What::Box => (90.0, 48.0),
        What::Frame => (150.0, 110.0),
        What::Pic => (50.0, 50.0),
        What::Stamp => (24.0, 24.0),
        _ => (50.0, 20.0),
    }
}

/// Kéo góc của món này thì giữ nguyên tỉ lệ.
fn keeps_shape(what: What) -> bool {
    matches!(what, What::Pic | What::Text | What::Stamp)
}

/// Xoay `t` theo tay, từ `p` tới `q`. Gần thẳng hay gần chéo thì dừng đúng ở đó, trừ khi `free`. `steps` là mỗi nấc 15 độ.
fn turned(t: &Thing, p: Spot, q: Spot, steps: bool, free: bool) -> Thing {
    let r = t.rect();
    let angle = |s: Spot| (s.y - r.cy()).atan2(s.x - r.cx()).to_degrees();
    let deg = t.turn() + angle(q) - angle(p);
    let to = |step: f64| (deg / step).round() * step;
    let deg = match steps {
        true => to(15.0),
        false if !free && (deg - to(45.0)).abs() < 4.0 => to(45.0),
        false => deg,
    };
    changed(t, |i| i.tilt = tidy_turn(deg))
}

/// `now` là `t` sau khi đổi cỡ như khi chưa xoay. Món đang nghiêng thì phải dời thêm, để góc bên kia đứng yên trên board:
/// đổi cỡ làm tâm chạy đi, mà món lại xoay quanh tâm.
pub fn anchored(t: &Thing, now: &Thing) -> Thing {
    if t.turn() == 0.0 {
        return now.clone();
    }
    let (old, r) = (t.rect(), now.rect());
    let mid = spin(Spot { x: r.cx(), y: r.cy() }, Spot { x: old.cx(), y: old.cy() }, t.turn());
    let fine = |v: f64| (v * 10.0).round() / 10.0;
    changed(now, |i| (i.x, i.y) = (fine(mid.x - r.w / 2.0), fine(mid.y - r.h / 2.0)))
}

/// Kéo góc hay cạnh `corner` đi `by`, rồi hút nó vào chỗ thẳng hàng. `tug` cho biết khung đang thấy còn phải nới bao nhiêu.
/// Món giữ tỉ lệ thì chỉ một chiều được hút, chiều kia đi theo tỉ lệ.
fn snug(t: &Thing, corner: &str, by: Spot, tug: impl Fn(&Rect) -> (f64, f64)) -> (f64, f64) {
    let (old, r) = (t.rect(), resized(t, corner, by.x, by.y).rect());
    let (dx, dy) = tug(&r);
    if dx == 0.0 && dy == 0.0 {
        return (by.x, by.y);
    }
    let x = if corner.contains('w') { r.x - old.x } else { r.r() - old.r() } + dx;
    let y = if corner.contains('n') { r.y - old.y } else { r.b() - old.b() } + dy;
    if !keeps_shape(t.what()) || corner.len() < 2 {
        return (x, y);
    }
    // `resized` lấy chiều nào kéo xa hơn, nên chiều không hút thì coi như kéo vào hết cỡ.
    let none = |minus: char| if corner.contains(minus) { f64::MAX } else { f64::MIN };
    if dy == 0.0 || (dx != 0.0 && dx.abs() <= dy.abs()) { (x, none('n')) } else { (none('w'), y) }
}

/// Đổi cỡ bằng cách kéo một góc (`nw`, `ne`, `sw`, `se`) hoặc một cạnh (`n`, `e`, `s`, `w`). Kéo góc của ảnh, chữ và sticker thì giữ
/// nguyên tỉ lệ; kéo cạnh của chữ thì chỉ đổi bề ngang. Ghi chú đã kéo bề cao thì giữ đúng cỡ đó, không tự dài ra theo chữ.
fn resized(t: &Thing, corner: &str, dx: f64, dy: f64) -> Thing {
    let r = t.rect();
    let least = least(t.what());
    let pull = |plus: char, minus: char, by: f64| if corner.contains(plus) { by } else if corner.contains(minus) { -by } else { 0.0 };
    let (w, h) = (r.w + pull('e', 'w', dx), r.h + pull('s', 'n', dy));
    let side = corner.len() < 2;
    let (wide, tall) = (corner.contains(['e', 'w']), corner.contains(['n', 's']));
    let (w, h) = if keeps_shape(t.what()) && !side {
        // Món vốn đã nhỏ hơn cỡ tối thiểu thì không bung ra khi vừa chạm vào góc.
        let least = (least.0 / r.w).max(least.1 / r.h).min(1.0);
        let k = (w / r.w).max(h / r.h).max(least);
        (near(r.w * k), near(r.h * k))
    } else {
        (near(w.max(least.0)), near(h.max(least.1)))
    };
    let what = t.what();
    changed(t, |i| {
        i.fixed |= (what == What::Note && tall) || (what == What::Text && side);
        // Chỉ món chữ to nhỏ theo khung. Cỡ chữ trong hình thì người dùng tự chọn.
        if what == What::Text && i.size > 0.0 && !side {
            i.size = near(i.size * w / r.w * 10.0) / 10.0;
        }
        if wide {
            (i.w, i.x) = (w, if corner.contains('w') { r.r() - w } else { r.x });
        }
        if tall {
            (i.h, i.y) = (h, if corner.contains('n') { r.b() - h } else { r.y });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(id: &str, kind: ItemKind, x: f64, w: f64) -> Thing {
        Thing { item: BoardItem { id: id.into(), kind, x, y: 0.0, w, h: 100.0, hue: Some(Hue::Sky), ..BoardItem::default() }, task: None }
    }

    #[test]
    fn a_picture_keeps_its_shape_and_the_far_corner_stays() {
        let t = thing("a", ItemKind::Image, 100.0, 200.0);
        let now = resized(&t, "nw", -100.0, 0.0);
        assert_eq!((now.w, now.h), (300.0, 150.0));
        assert_eq!((now.x + now.w, now.y + now.h), (300.0, 100.0));
        assert_eq!(resized(&t, "se", -900.0, -900.0).w, 100.0);
        let thin = thing("a", ItemKind::Image, 0.0, 40.0);
        assert_eq!(resized(&thin, "se", 1.0, 1.0).w, 41.0);
    }

    #[test]
    fn a_note_can_be_made_smaller_than_its_words() {
        let t = changed(&thing("a", ItemKind::Note, 100.0, 146.0), |i| i.text = "một hai ba bốn ".repeat(10));
        assert!(t.rect().h > 300.0 && !t.fixed);
        let now = resized(&t, "se", -40.0, 90.0 - t.rect().h);
        assert_eq!((now.size(), now.fixed), ((106.0, 90.0), true));
        assert_eq!(resized(&t, "nw", 900.0, 900.0).size(), (90.0, 60.0));
        assert!(!resized(&thing("b", ItemKind::Shape, 0.0, 150.0), "se", 9.0, 9.0).fixed);
    }

    #[test]
    fn words_grow_with_their_box() {
        let t = changed(&thing("a", ItemKind::Text, 0.0, 200.0), |i| i.size = 26.0);
        assert_eq!(resized(&t, "se", 200.0, 0.0).item.size, 52.0);
    }

    #[test]
    fn a_turned_item_grows_from_the_far_corner() {
        let t = changed(&thing("a", ItemKind::Shape, 0.0, 200.0), |i| i.tilt = 90.0);
        // Góc trên trái của hình, sau khi xoay một phần tư vòng, nằm ở trên bên phải.
        let far = |t: &Thing| {
            let r = t.rect();
            let p = spin(Spot { x: r.x, y: r.y }, Spot { x: r.cx(), y: r.cy() }, t.turn());
            (near(p.x), near(p.y))
        };
        let now = anchored(&t, &resized(&t, "se", 60.0, 40.0));
        assert_eq!((now.w, now.h, far(&now)), (260.0, 140.0, far(&t)));
    }

    #[test]
    fn turning_stops_at_straight_and_at_steps() {
        let t = thing("a", ItemKind::Shape, 0.0, 100.0);
        let to = |x: f64, y: f64, steps, free| turned(&t, Spot { x: 50.0, y: 0.0 }, Spot { x, y }, steps, free).tilt;
        assert_eq!(to(100.0, 50.0, false, false), 90.0);
        assert_eq!((to(52.0, 0.0, false, false), to(52.0, 0.0, false, true)), (0.0, 2.0));
        assert_eq!(to(70.0, 0.0, true, false), 15.0);
    }

    #[test]
    fn a_dragged_corner_stops_in_line() {
        let shape = thing("a", ItemKind::Shape, 0.0, 200.0);
        assert_eq!(snug(&shape, "se", Spot { x: 40.0, y: 10.0 }, |_| (3.0, 0.0)), (43.0, 10.0));
        // Ảnh giữ tỉ lệ: mép phải vào đúng chỗ, bề cao đi theo.
        let pic = thing("b", ItemKind::Image, 0.0, 200.0);
        let (x, y) = snug(&pic, "se", Spot { x: 40.0, y: 10.0 }, |_| (-20.0, 0.0));
        assert_eq!(resized(&pic, "se", x, y).size(), (220.0, 110.0));
    }

    #[test]
    fn letters_in_a_shape_keep_their_size() {
        let t = changed(&thing("a", ItemKind::Shape, 0.0, 200.0), |i| i.size = 24.0);
        assert_eq!(resized(&t, "se", 200.0, 100.0).item.size, 24.0);
    }

    #[test]
    fn a_side_only_changes_one_measure() {
        let text = changed(&thing("a", ItemKind::Text, 100.0, 200.0), |i| i.size = 26.0);
        let now = resized(&text, "w", 50.0, 70.0);
        assert_eq!((now.x, now.w, now.h, now.item.size, now.fixed), (150.0, 150.0, 100.0, 26.0, true));
        let note = thing("b", ItemKind::Note, 0.0, 146.0);
        let wide = resized(&note, "e", 54.0, 70.0);
        assert_eq!((wide.w, wide.h, wide.fixed), (200.0, 100.0, false));
        assert_eq!(resized(&note, "s", 54.0, 70.0).size(), (146.0, near(note.rect().h + 70.0)));
    }

    #[test]
    fn sweeping_a_whole_frame_takes_the_frame_and_not_its_contents() {
        let kid = changed(&thing("kid", ItemKind::Note, 10.0, 110.0), |i| i.frame = Some("f".into()));
        let all: Vec<One> = [thing("f", ItemKind::Frame, 0.0, 300.0), kid, thing("n", ItemKind::Note, 400.0, 110.0)].map(One::from).into();
        let over = |x: f64, w: f64| Rect { x, y: -10.0, w, h: 500.0 };
        assert_eq!(swept(&all, &over(-10.0, 500.0)), ["f", "n"]);
        assert_eq!(swept(&all, &over(50.0, 100.0)), ["kid"]);
        let arrow = changed(&thing("l", ItemKind::Arrow, 0.0, 0.0), |i| (i.a, i.b) = (Some(Spot { x: 0.0, y: 50.0 }), Some(Spot { x: 200.0, y: 50.0 })));
        let all = [One::from(arrow)];
        assert_eq!((swept(&all, &over(-10.0, 300.0)).len(), swept(&all, &over(50.0, 300.0)).len()), (1, 0));
    }
}
