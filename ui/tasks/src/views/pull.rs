//! Kéo một cạnh của việc trên lịch. Tháng: ngày đầu, ngày cuối. Ngày: giờ bắt đầu, giờ kết thúc, từng nấc 15 phút.
//! Kéo giờ thì Effort đi theo độ dài, trừ khi người dùng đã tự chọn Effort.
use super::cal_data::Reach;
use crate::prelude::*;
use blitz_core::fmt;
use blitz_core::time::add_days;
use leptos::wasm_bindgen::{JsCast, closure::Closure};
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::Element;

type Point = (f64, f64);

fn point(e: &ev::PointerEvent) -> Point {
    (e.client_x() as f64, e.client_y() as f64)
}

/// Ngày hoặc phút nằm dưới con trỏ, tính như chữ trong `data-drop`. Hàng "Cả ngày" thì không có phút.
fn under((x, y): Point, up: bool) -> Option<i64> {
    let css = if up { r#"[data-drop^="hour:"]"# } else { r#"[data-drop^="day:"]"# };
    let all = document().elements_from_point(x as f32, y as f32);
    let cell = all.iter().filter_map(|e| e.dyn_into::<Element>().ok()).find_map(|e| e.closest(css).ok().flatten())?;
    let key = cell.get_attribute("data-drop")?;
    let mut parts = key.split(':').skip(1);
    let day: i64 = parts.next()?.parse().ok()?;
    if !up {
        return Some(day);
    }
    let from: f64 = parts.next()?.parse().ok()?;
    let r = cell.get_bounding_client_rect();
    Some(((from + 15.0 * (y - r.top()) / r.height()) / 15.0).round() as i64 * 15)
}

/// Kéo tới sát mép thì lịch tự cuộn.
fn roll(s: State, (x, y): Point) {
    let Some(area) = s.find_in_board("[data-hours]").or_else(|| s.find_in_board("[data-scroll]")) else { return };
    let low = if area.has_attribute("data-hours") { 44.0 } else { 110.0 };
    let b = area.get_bounding_client_rect();
    if x <= b.left() || x >= b.right() {
        return;
    }
    if y > b.top() && y < b.top() + 60.0 {
        area.set_scroll_top(area.scroll_top() - 14);
    } else if y > b.bottom() - low {
        area.set_scroll_top(area.scroll_top() + 14);
    }
}

/// Nghe Esc trước mọi nơi khác, để nó chỉ thôi kéo chứ không đóng thêm gì.
struct Esc(Closure<dyn FnMut(web_sys::KeyboardEvent)>);

impl Esc {
    fn listen(mut f: impl FnMut() + 'static) -> Esc {
        let on = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
            if e.key() == "Escape" {
                e.prevent_default();
                e.stop_propagation();
                f();
            }
        });
        let _ = window().add_event_listener_with_callback_and_bool("keydown", on.as_ref().unchecked_ref(), true);
        Esc(on)
    }
}

impl Drop for Esc {
    fn drop(&mut self) {
        let _ = window().remove_event_listener_with_callback_and_bool("keydown", self.0.as_ref().unchecked_ref(), true);
    }
}

#[derive(Default)]
struct Live {
    now: Option<Reach>,
    esc: Option<Esc>,
    /// Đã bấm Esc: thả tay ra cũng không ghi gì.
    off: bool,
}

pub fn pull(s: State, id: &str, edge: Edge, e: ev::PointerEvent) {
    if e.button() != 0 {
        return;
    }
    let Some(t) = s.task(id) else { return };
    let Some(was) = Reach::of(&t) else { return };
    let up = matches!(edge, Edge::Top | Edge::Bottom);
    // Việc chưa kéo cạnh bao giờ thì chưa có giờ kết thúc: bắt đầu từ chỗ đang thấy trên lịch.
    let was = if up { Reach { until: Some(was.till(t.effort)), ..was } } else { was };
    let (start, today) = (point(&e), s.today());
    let live = Rc::new(RefCell::new(Live::default()));
    let show = {
        let id = t.id.clone();
        move |r: Reach| s.pull.set(Some(Pull { id: id.clone(), up, plan: Some(r.plan), time: r.time, until: r.until, text: r.text(edge, today) }))
    };
    let (mine, effort) = (live.clone(), t.effort);
    let go = move |ev: ev::PointerEvent| {
        let at = point(&ev);
        if mine.borrow().off {
            return;
        }
        if mine.borrow().now.is_none() {
            if (at.0 - start.0).hypot(at.1 - start.1) < 4.0 {
                return;
            }
            s.menu.set(None);
            s.pop.set(Pop::Shut);
            let quit = Rc::downgrade(&mine);
            let esc = Esc::listen(move || {
                if let Some(live) = quit.upgrade() {
                    live.borrow_mut().off = true;
                }
                s.pull.set(None);
            });
            *mine.borrow_mut() = Live { now: Some(was), esc: Some(esc), off: false };
            show(was);
        }
        ev.prevent_default();
        s.ghost.set(s.spot_at(at.0, at.1));
        let to = under(at, up).map(|n| if up { was.to_minute(edge, n, effort) } else { was.to_day(edge, add_days(today, n)) });
        if let Some(to) = to.filter(|to| mine.borrow().now != Some(*to)) {
            mine.borrow_mut().now = Some(to);
            show(to);
        }
        roll(s, at);
    };
    let end = move |ev: ev::PointerEvent| {
        let Live { now, esc, off } = live.take();
        drop(esc);
        let Some(to) = now else { return };
        s.pull.set(None);
        s.eat_click();
        if off || ev.type_() == "pointercancel" || to == was {
            return;
        }
        let edits = vec![if up { Edit::Time(to.time, to.until) } else { Edit::Plan(Some(to.plan)) }];
        let mut after = blitz_core::Task { plan: Some(to.plan), time: to.time, until: to.until, repeat: None, ..t.clone() };
        after.settle_effort();
        let when = fmt::when(&after, today);
        let said = if after.effort == t.effort { t!("“{}” vào {}", t.title, when) } else { t!("“{}” vào {}, giờ là việc {}", t.title, when, after.effort.label()) };
        s.edit_said(&t.id, edits, said);
    };
    Drag::start(go, end);
}

/// Chữ đi theo con trỏ khi đang kéo cạnh, đè lên cả màn để con trỏ giữ nguyên một hình.
#[component]
pub fn PullTip() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.pull.with(Option::is_some));
    view! {
        <Show when=yes!(on)>
            <Tip />
        </Show>
    }
}

#[component]
fn Tip() -> impl IntoView {
    let s = State::here();
    let tip = NodeRef::<html::Span>::new();
    let text = calc(move || s.pull.with(|p| p.as_ref().map(|p| p.text.clone())));
    let cursor = calc(move || if s.pull.with(|p| p.as_ref().is_some_and(|p| p.up)) { "ns-resize" } else { "ew-resize" });
    let place = move || {
        let _ = text.get();
        let (x, y) = s.ghost.get();
        let wide = tip.get().map_or(0.0, |t| t.offset_width() as f64);
        let x = (x + 16.0).min(s.rw.get() - wide - 10.0);
        let y = (y - if s.touch { 76.0 } else { 40.0 }).max(8.0);
        format!("position: absolute; left: 0; top: 0; padding: 5px 11px 6px; border-radius: 11px; background: var(--slab); color: #ffffff; font: 800 14px/20px Nunito, sans-serif; white-space: nowrap; transform: translate({x}px, {y}px)")
    };
    view! {
        <div aria-hidden="true" style=css!("position: absolute; inset: 0; z-index: 61; user-select: none; cursor: {}", cursor)>
            <span node_ref=tip style=place>
                <span>{txt!(text)}</span>
            </span>
        </div>
    }
}
