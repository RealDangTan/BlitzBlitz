//! Chuột và ngón tay trên mặt vẽ. Đang kéo thì chỉ đổi bản tạm; thả tay mới gửi đi, nên một lần kéo là một bước.

use super::bench::{Bench, on_ui};
use super::ops::{changed, shift};
use super::scene::One;
use super::state::{Fit, Side, Sketch, Tool};
use crate::dom::element;
use crate::prelude::*;
use std::cell::{Cell, RefCell};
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

thread_local! {
    /// Các ngón đang chạm mặt vẽ và chỗ của chúng.
    static FINGERS: RefCell<Vec<(i32, f64, f64)>> = const { RefCell::new(Vec::new()) };
}

pub fn at(e: &ev::PointerEvent) -> (f64, f64) {
    (e.client_x() as f64, e.client_y() as f64)
}

/// Theo dõi ngón tay suốt thời gian màn đang mở, để biết lúc nào có hai ngón.
pub fn track_fingers() {
    let live = [
        window_event_listener(ev::pointermove, |e| {
            let (x, y) = at(&e);
            FINGERS.with_borrow_mut(|f| f.iter_mut().filter(|f| f.0 == e.pointer_id()).for_each(|f| *f = (f.0, x, y)));
        }),
        window_event_listener(ev::pointerup, |e| FINGERS.with_borrow_mut(|f| f.retain(|f| f.0 != e.pointer_id()))),
        window_event_listener(ev::pointercancel, |e| FINGERS.with_borrow_mut(|f| f.retain(|f| f.0 != e.pointer_id()))),
    ];
    on_cleanup(move || {
        live.into_iter().for_each(WindowListenerHandle::remove);
        FINGERS.with_borrow_mut(Vec::clear);
    });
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
        // Dời mặt vẽ thì bắt đầu từ trên tên board hay khung chọn cũng được.
        let pan = matches!(e.button(), 1 | 2);
        let on_grip = || element(e.target()).and_then(|t| t.closest("[data-grip],[data-port]").ok().flatten()).is_some();
        let off = if pan { on_ui(&e, "") && !on_grip() } else { on_ui(&e, ",[data-title],button") };
        if off {
            return;
        }
        let (x, y) = at(&e);
        if self.touch {
            self.never_mind("hold");
            let count = FINGERS.with_borrow_mut(|f| {
                f.retain(|f| f.0 != e.pointer_id());
                f.push((e.pointer_id(), x, y));
                f.len()
            });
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
        let (tool, hand) = (self.tool.get_untracked(), self.hand.get_untracked());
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
            if e.button() != 2 {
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
            Tool::Image | Tool::Task => {}
        }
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
            FINGERS.with_borrow(|f| match f[..] {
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
        let ids = FINGERS.with_borrow(|f| f.iter().map(|f| f.0).collect());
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
    fn drag_items(self, f: Finger, group: Vec<Id>, tapped: impl FnOnce(bool) + 'static) {
        let from = self.with_inside(&group);
        let start = self.spot(f.x, f.y);
        let ids: HashSet<Id> = from.iter().map(|t| t.id.clone()).collect();
        let alone = Cell::new((self.touch && group.len() < 2).then(|| group.clone()));
        let go = move |e: &ev::PointerEvent| {
            let now = self.spot_of(e);
            self.never_mind("hold");
            if let Some(one) = alone.take() {
                self.pick(one);
            }
            self.show_all(from.iter().map(|t| changed(t, |i| shift(i, now.x - start.x, now.y - start.y))));
        };
        self.held.set_value(ids.clone());
        self.follow(f, go, move |_, moved| {
            self.held.set_value(HashSet::new());
            self.never_mind("hold");
            if !moved {
                tapped(group.len() > 1);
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
        self.picking.set(false);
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
            let draft = BoardItem { from: Some(id.clone()), a: Some(a), b: Some(p), look: "curve".into(), ink: WIRE_INK.into(), ..self.fresh(ItemKind::Arrow, 0.0, 0.0) };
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
        let go = move |e: &ev::PointerEvent| {
            let q = self.spot_of(e);
            self.hold(self.reshaped(&t, &corner, q.x - p.x, q.y - p.y));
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

    /// Món chữ sau khi kéo thì đo lại chữ, rồi giữ yên mép ở phía bên kia.
    fn reshaped(self, t: &Thing, grip: &str, dx: f64, dy: f64) -> Thing {
        let now = self.fit_text(resized(t, grip, dx, dy), f64::INFINITY);
        if now.what() != What::Text {
            return now;
        }
        let (r, (w, h)) = (t.rect(), now.size());
        changed(&now, |i| {
            i.x = if grip.contains('w') { r.r() - w } else { r.x };
            i.y = if grip.contains('n') { r.b() - h } else { r.y };
        })
    }

    // ---- Bấm

    /// Bấm hai lần: gõ chữ, hoặc mở Task của thẻ.
    pub fn twice(self, e: ev::MouseEvent) {
        if on_ui(&e, ",button") {
            return;
        }
        if let Some(t) = self.under_of(&e) {
            self.enter(&t);
        }
    }

    /// Vào sửa một món: gõ chữ, hoặc mở Task của thẻ. Trả về `false` khi món này không có gì để sửa.
    pub fn enter(self, t: &Thing) -> bool {
        if t.takes_words() {
            self.write_on(&t.id);
        } else if t.what() == What::Card {
            self.open_task(&t.id);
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

/// Rung nhẹ một cái, để biết đã giữ đủ lâu.
fn buzz() {
    let Ok(nav) = js_sys::Reflect::get(&window(), &"navigator".into()) else { return };
    let vibrate = js_sys::Reflect::get(&nav, &"vibrate".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(f) = vibrate {
        let _ = f.call1(&nav, &12.into());
    }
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
        _ => m.touches(&t.rect()),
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
        _ => (50.0, 20.0),
    }
}

/// Đổi cỡ bằng cách kéo một góc (`nw`, `ne`, `sw`, `se`) hoặc một cạnh (`n`, `e`, `s`, `w`). Kéo góc của ảnh và chữ thì giữ
/// nguyên tỉ lệ; kéo cạnh của chữ thì chỉ đổi bề ngang. Ghi chú đã kéo bề cao thì giữ đúng cỡ đó, không tự dài ra theo chữ.
fn resized(t: &Thing, corner: &str, dx: f64, dy: f64) -> Thing {
    let r = t.rect();
    let least = least(t.what());
    let pull = |plus: char, minus: char, by: f64| if corner.contains(plus) { by } else if corner.contains(minus) { -by } else { 0.0 };
    let (w, h) = (r.w + pull('e', 'w', dx), r.h + pull('s', 'n', dy));
    let side = corner.len() < 2;
    let (wide, tall) = (corner.contains(['e', 'w']), corner.contains(['n', 's']));
    let (w, h) = if matches!(t.what(), What::Pic | What::Text) && !side {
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
        if i.size > 0.0 && !side {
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
