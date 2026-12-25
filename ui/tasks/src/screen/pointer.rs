//! Ngón tay và con chuột: giữ yên, vuốt, kéo nền để cuộn. Chưa biết gì về việc hay nhóm.
use crate::prelude::*;
use kit::sort::{HOLD_MS, STILL};
pub use kit::sort::{every_frame, far, nudge, point};
use leptos::wasm_bindgen::{JsCast, closure::Closure};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use web_sys::Element;

/// Phần tử vừa bị nhấn, hoặc cha gần nhất của nó khớp `css`.
pub fn target_in(e: &ev::PointerEvent, css: &str) -> Option<Element> {
    e.target()?.dyn_into::<Element>().ok()?.closest(css).ok()?
}

fn smooth(calm: bool) -> web_sys::ScrollBehavior {
    if calm { web_sys::ScrollBehavior::Auto } else { web_sys::ScrollBehavior::Smooth }
}

pub fn scroll_by(el: &Element, left: f64, top: f64) {
    let to = web_sys::ScrollToOptions::new();
    to.set_left(left);
    to.set_top(top);
    to.set_behavior(smooth(calm_motion()));
    el.scroll_by_with_scroll_to_options(&to);
}

fn scroll_left_to(el: &Element, left: f64) {
    let to = web_sys::ScrollToOptions::new();
    to.set_left(left);
    to.set_behavior(smooth(calm_motion()));
    el.scroll_to_with_scroll_to_options(&to);
}

/// Bề ngang thật của khối khi chưa bị thu phóng.
fn natural(el: &Element) -> f64 {
    el.dyn_ref::<web_sys::HtmlElement>().map_or(0.0, |e| e.offset_width() as f64)
}

impl State {
    /// Màn đang được thu phóng bao nhiêu lần so với kích thước thật.
    pub fn scale(self) -> f64 {
        let k = self.root.get_untracked().map(|r| r.get_bounding_client_rect().width() / natural(&r));
        k.filter(|k| k.is_finite() && *k > 0.0).unwrap_or(1.0)
    }

    /// Đổi một điểm trên cửa sổ sang toạ độ của màn.
    pub fn spot_at(self, x: f64, y: f64) -> (f64, f64) {
        let Some(root) = self.root.get_untracked() else { return (x, y) };
        let (r, k) = (root.get_bounding_client_rect(), self.scale());
        ((x - r.left()) / k, (y - r.top()) / k)
    }

    /// Con trỏ vào sâu `deep` trong dải mép rộng `wide` thì cuộn nhanh bao nhiêu, px mỗi giây. Có khi vừa cầm lên đã ở
    /// sát mép, nên phải kéo về phía mép đó thì mới cuộn: `toward` là đã kéo được bao xa.
    pub fn edge_speed(self, toward: f64, deep: f64, wide: f64) -> f64 {
        // Điện thoại chỉ thấy một cột mỗi lần, nhanh quá thì không dừng kịp ở cột bên cạnh.
        let fast = if self.phone { 560.0 } else { 960.0 };
        if toward > STILL { (deep / wide).clamp(0.0, 1.0) * fast } else { 0.0 }
    }

    /// Giữ yên một nhịp thì `begin` chạy; đi trước đó thì thôi.
    pub fn hold_still(self, e: &ev::PointerEvent, begin: impl FnOnce() + 'static) {
        let start = point(e);
        let live: Rc<RefCell<Option<Drag>>> = Rc::default();
        let stop = {
            let live = live.clone();
            move || {
                self.never("press");
                if let Some(d) = live.borrow_mut().take() {
                    d.stop();
                }
            }
        };
        let quit = stop.clone();
        let drag = Drag::start(
            move |ev| {
                if far(point(&ev), start) > STILL {
                    quit();
                }
            },
            {
                let stop = stop.clone();
                move |_| stop()
            },
        );
        *live.borrow_mut() = Some(drag);
        self.later("press", HOLD_MS, move || {
            stop();
            begin();
        });
    }

    /// Nhấc tay sau khi kéo thì cú chạm trình duyệt gửi theo không tính là bấm.
    pub fn eat_click(self) {
        self.skip.set_value(true);
        let stop = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
            e.stop_propagation();
            e.prevent_default();
        });
        let _ = window().add_event_listener_with_callback_and_bool("click", stop.as_ref().unchecked_ref(), true);
        set_timeout(
            move || {
                self.skip.set_value(false);
                let _ = window().remove_event_listener_with_callback_and_bool("click", stop.as_ref().unchecked_ref(), true);
            },
            Duration::from_millis(60),
        );
    }

    /// Kéo tay trên nền hay trên thẻ đều là cuộn bảng. Dùng cho điện thoại.
    fn sweep(self, e: &ev::PointerEvent, apply: impl Fn((f64, f64)) + 'static, done: impl FnOnce((f64, f64)) + 'static) {
        let typing = if e.pointer_type() == "touch" { "input" } else { "input,textarea" };
        if e.button() != 0 || target_in(e, typing).is_some() {
            return;
        }
        let (start, k) = (point(e), self.scale());
        let last = Rc::new(RefCell::new(None::<(f64, f64)>));
        let seen = last.clone();
        Drag::start(
            move |ev| {
                if self.drag.with_untracked(Option::is_some) || self.carrying.get_value() {
                    return;
                }
                let p = ((ev.client_x() as f64 - start.0) / k, (ev.client_y() as f64 - start.1) / k);
                if seen.borrow().is_none() && p.0.hypot(p.1) <= STILL {
                    return;
                }
                *seen.borrow_mut() = Some(p);
                apply(p);
            },
            move |_| {
                if let Some(d) = last.take() {
                    self.eat_click();
                    done(d);
                }
            },
        );
    }

    /// Dời một điểm theo tay, bắt đầu từ `start`. Không chạy khi nhấn vào nút hay ô nhập.
    fn slide(self, e: &ev::PointerEvent, start: (f64, f64), apply: impl Fn((f64, f64)) + 'static, done: impl FnOnce((f64, f64)) + 'static) {
        if e.button() != 0 || target_in(e, "input,textarea,button").is_some() {
            return;
        }
        let (from, k) = (point(e), self.scale());
        let last = Rc::new(RefCell::new(None::<(f64, f64)>));
        let seen = last.clone();
        Drag::start(
            move |ev| {
                ev.prevent_default();
                let p = (start.0 + (ev.client_x() as f64 - from.0) / k, start.1 + (ev.client_y() as f64 - from.1) / k);
                *seen.borrow_mut() = Some(p);
                apply(p);
            },
            move |_| {
                if let Some(p) = last.take() {
                    done(p);
                }
            },
        );
    }

    /// Kéo chỗ trống trên bảng Kanban để cuộn. Điện thoại dùng ngón tay thì trình duyệt tự cuộn; dùng chuột thì vuốt giả,
    /// thả ra là dừng đúng một cột.
    pub fn board_pan(self, e: ev::PointerEvent) {
        let touch = e.pointer_type() == "touch";
        let Some(area) = e.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        if touch {
            return;
        }
        let from = (area.scroll_left() as f64, area.scroll_top() as f64);
        if !self.phone {
            if target_in(&e, "[data-sec],[data-note],[data-add-section]").is_none() {
                self.slide(
                    &e,
                    from,
                    move |p| {
                        area.set_scroll_left((2.0 * from.0 - p.0) as i32);
                        area.set_scroll_top((2.0 * from.1 - p.1) as i32);
                    },
                    |_| {},
                );
            }
            return;
        }
        let still = area.clone();
        self.sweep(
            &e,
            move |d| {
                let _ = web_sys::HtmlElement::style(&area).set_property("scroll-snap-type", "none");
                area.set_scroll_left((from.0 - d.0) as i32);
            },
            move |d| {
                const STEP: f64 = 312.0;
                let cols = if d.0.abs() < 40.0 { 0.0 } else { -d.0.signum() * (d.0.abs() / STEP).round().max(1.0) };
                let end = (still.scroll_width() - still.offset_width()) as f64;
                scroll_left_to(&still, (((from.0 / STEP).round() + cols) * STEP).clamp(0.0, end.max(0.0)));
                self.later("snap", 420, move || {
                    if self.drag.with_untracked(Option::is_none) {
                        let _ = web_sys::HtmlElement::style(&still).set_property("scroll-snap-type", "x mandatory");
                    }
                });
            },
        );
    }
}
