//! Sắp khối trên Main: kéo để dời, đổi độ rộng, cất vào khay. Thứ tự nào là đúng thì `core` tính, ở đây chỉ gửi đi.
use crate::dom::near;
use crate::prelude::*;
use blitz_core::act::MainEdit;
use blitz_core::blocks::{self, Slot};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, ResizeObserver};

/// Kéo quá chừng này mới là kéo, chưa tới thì vẫn là bấm.
const LIFT: f64 = 6.0;
/// Lưới của Main chia hàng nhỏ chừng này, để khối cao thấp khác nhau vẫn khít.
const ROW: i32 = 4;

impl State {
    pub(super) fn start_arrange(self) {
        self.cover_open.set(false);
        self.app.said.set(None);
        self.arrange.set(true);
        request_animation_frame(move || {
            if let Some(b) = self.scroller() {
                b.set_scroll_top(0);
            }
        });
    }

    /// Thôi sắp khối. Đang kéo dở thì khối về chỗ cũ.
    pub(super) fn stop_arrange(self) {
        batch(|| {
            self.arrange.set(false);
            self.drop_drag();
        });
    }

    /// Bỏ lần kéo đang dở, khối về chỗ cũ.
    pub(super) fn drop_drag(self) {
        if self.drag.with_untracked(Option::is_some) {
            batch(|| {
                self.drag.set(None);
                self.over_tray.set(false);
                self.lay.set(None);
            });
        }
    }

    /// Các khối đang nằm trên trang, theo thứ tự.
    fn page_ids(self) -> Vec<Id> {
        self.lay.get_untracked().unwrap_or_else(|| self.app.peek(|d| blocks::slots(d).into_iter().filter(|s| !s.block.hidden).map(|s| s.block.id).collect()))
    }

    /// Gọi khi vừa nhấn vào một khối hay một miếng trong khay.
    pub(super) fn grab_block(self, slot: Slot, e: ev::PointerEvent) {
        let on_button = near(&e, "button").is_some() && near(&e, "[data-tray], [data-hold]").is_none();
        if e.button() != 0 || on_button || !self.arrange.get_untracked() || self.drag.with_untracked(Option::is_some) {
            return;
        }
        let from = (e.client_x() as f64, e.client_y() as f64);
        let start = self.page_ids();
        let id = slot.block.id.clone();
        let title = slot.title.clone();
        let lifted = Rc::new(Cell::new(false));
        let go = {
            let (lifted, start, id, over) = (lifted.clone(), start.clone(), id.clone(), RefCell::new(String::new()));
            move |e: ev::PointerEvent| {
                let (x, y) = (e.client_x() as f64, e.client_y() as f64);
                if !lifted.get() {
                    if (x - from.0).hypot(y - from.1) < LIFT || !self.arrange.get_untracked() {
                        return;
                    }
                    lifted.set(true);
                    self.app.said.set(None);
                    self.lay.set(Some(start.clone()));
                    self.drag.set(Some(slot.clone()));
                } else if self.drag.with_untracked(Option::is_none) {
                    return;
                }
                self.drag_at.set(self.spot_at(x, y));
                let under = document().element_from_point(x as f32, y as f32);
                let hit = |css: &str| under.as_ref().and_then(|el| el.closest(css).ok().flatten());
                let tray = hit("[data-tray]").is_some();
                let now = if tray { "tray".to_owned() } else { hit("[data-block]").and_then(|b| b.get_attribute("data-block")).unwrap_or_default() };
                if *over.borrow() != now {
                    self.over_tray.set(tray);
                    if !tray && !now.is_empty() && now != id {
                        self.lay.update(|l| {
                            if let Some(l) = l
                                && let Some(to) = l.iter().position(|x| *x == now)
                            {
                                *l = moved_to(std::mem::take(l), &id, to);
                            }
                        });
                    }
                    *over.borrow_mut() = now;
                }
                if !tray {
                    self.scroll_near(y);
                }
            }
        };
        let end = move |e: ev::PointerEvent| {
            if !lifted.get() || self.drag.with_untracked(Option::is_none) {
                return;
            }
            let (tray, now) = (self.over_tray.get_untracked(), self.page_ids());
            if e.type_() == "pointercancel" {
                return self.drop_drag();
            }
            self.eat_click();
            batch(|| {
                self.drag.set(None);
                self.over_tray.set(false);
            });
            let to: Vec<Id> = if tray { start.iter().filter(|x| **x != id).cloned().collect() } else { now };
            if to == start {
                self.lay.set(None);
            } else {
                self.lay_out(to, tray.then(|| t!("Đã cất {title}", title)));
            }
        };
        Drag::start(go, end);
    }

    /// Kéo tới gần mép trên hay mép dưới thì trang tự cuộn.
    fn scroll_near(self, y: f64) {
        let Some(area) = self.scroller() else { return };
        let r = area.get_bounding_client_rect();
        if y < r.top() + 90.0 {
            area.set_scroll_top(area.scroll_top() - 14);
        } else if y > r.bottom() - 150.0 {
            area.set_scroll_top(area.scroll_top() + 14);
        }
    }

    /// Ghi thứ tự mới. `lay` giữ trang đứng yên như lúc thả tay cho tới khi ghi xong.
    fn lay_out(self, ids: Vec<Id>, text: Option<String>) {
        self.lay.set(Some(ids.clone()));
        spawn_local(async move {
            let done = self.app.act(Action::Main(MainEdit::Lay { ids: ids.clone() })).await;
            // Trong lúc chờ mà người dùng đã kéo tiếp thì để lần kéo đó tự dọn.
            if self.drag.with_untracked(Option::is_none) && self.lay.with_untracked(|l| l.as_ref() == Some(&ids)) {
                self.lay.set(None);
            }
            match (done, text) {
                (Ok(r), Some(text)) => self.app.say_undo(text, r.batch),
                (Ok(_), None) => {}
                (Err(e), _) => self.app.say(e.0),
            }
        });
    }

    pub(super) fn hide_block(self, slot: &Slot) {
        let ids = self.page_ids().into_iter().filter(|x| *x != slot.block.id).collect();
        self.lay_out(ids, Some(t!("Đã cất {}", slot.title)));
    }

    fn show_block(self, id: Id) {
        if !self.skip.get_value() {
            let mut ids = self.page_ids();
            ids.push(id);
            self.lay_out(ids, None);
        }
    }

    pub(super) fn size_block(self, id: &str, span: u8) {
        self.app.send(Action::Main(MainEdit::Size { id: id.into(), span }));
    }
}

/// Các khối trên trang, và các khối đang cất.
pub(super) fn walls(s: State) -> (Memo<Vec<Slot>>, Memo<Vec<Slot>>) {
    let all = s.app.memo(|d, _| blocks::slots(d));
    let page = Memo::new(move |_| match s.lay.get() {
        Some(ids) => all.with(|all| ids.iter().filter_map(|id| all.iter().find(|x| x.block.id == *id)).cloned().collect::<Vec<_>>()),
        None => all.with(|all| all.iter().filter(|x| !x.block.hidden).cloned().collect()),
    });
    let tray = Memo::new(move |_| page.with(|page| all.with(|all| all.iter().filter(|x| !page.iter().any(|p| p.block.id == x.block.id)).cloned().collect::<Vec<_>>())));
    (page, tray)
}

// ---- Xếp khít

type Places = StoredValue<HashMap<String, (i32, i32)>>;

/// Mỗi khối cao đúng bằng ruột của nó, nên khối nhỏ tự chui vào chỗ trống. Đang sắp thì khối trượt tới chỗ mới.
/// `changed` đọc những signal làm trang xếp lại.
pub(super) fn keep_fit(s: State, wall: NodeRef<html::Div>, changed: impl Fn() + 'static) {
    let was: Places = StoredValue::default();
    let watch = StoredValue::new_local(None::<ResizeObserver>);
    Effect::new(move |_| {
        let Some(el) = wall.get() else { return };
        let fit = Closure::<dyn Fn()>::new(move || settle(s, &el, was));
        let Ok(eye) = ResizeObserver::new(fit.as_ref().unchecked_ref()) else { return };
        fit.forget();
        watch.set_value(Some(eye.clone()));
        on_cleanup(move || eye.disconnect());
    });
    Effect::new(move |_| {
        changed();
        let Some(el) = wall.get() else { return };
        request_animation_frame(move || {
            settle(s, &el, was);
            let _ = watch.try_with_value(|w| {
                let Some(w) = w else { return };
                blocks_in(&el).iter().filter_map(fit_of).for_each(|f| w.observe(&f));
            });
        });
    });
}

fn blocks_in(wall: &Element) -> Vec<HtmlElement> {
    let Ok(all) = wall.query_selector_all("[data-block]") else { return vec![] };
    (0..all.length()).filter_map(|i| all.get(i)?.dyn_into().ok()).collect()
}

fn fit_of(block: &HtmlElement) -> Option<HtmlElement> {
    block.query_selector("[data-fit]").ok()??.dyn_into().ok()
}

/// Cho mỗi khối đúng chiều cao của ruột nó. Chưa qua bước này thì trang còn ngắn, nên ai muốn cuộn tới một chỗ trên trang
/// vừa mở lại thì phải gọi trước.
pub(super) fn fit_blocks(page: &Element) -> Vec<HtmlElement> {
    let all = blocks_in(page);
    for el in &all {
        let Some(fit) = fit_of(el) else { continue };
        let rows = format!("span {}", ((fit.offset_height() + ROW - 1) / ROW).max(1));
        let style = el.style();
        if style.get_property_value("grid-row-end").is_ok_and(|now| now != rows) {
            let _ = style.set_property("grid-row-end", &rows);
        }
    }
    all
}

fn settle(s: State, wall: &HtmlElement, was: Places) {
    let all = fit_blocks(wall);
    let glide = s.arrange.get_untracked() && !calm_motion();
    let now: HashMap<String, (i32, i32)> = all.iter().filter_map(|el| Some((el.get_attribute("data-block")?, (el.offset_left(), el.offset_top())))).collect();
    let Some(old) = was.try_update_value(|w| std::mem::replace(w, now.clone())) else { return };
    if !glide {
        return;
    }
    for el in &all {
        let id = el.get_attribute("data-block").unwrap_or_default();
        let (Some(a), Some(b)) = (old.get(&id), now.get(&id)) else { continue };
        if a != b {
            let from = format!("translate({}px, {}px)", a.0 - b.0, a.1 - b.1);
            animate(el, json!([{ "transform": from }, { "transform": "none" }]), json!({ "duration": 220, "easing": "cubic-bezier(.2,.8,.3,1)" }));
        }
    }
}

// ---- Khay và khối đang theo tay

/// Khay ở đáy màn, giữ những khối chưa cần. Kéo khối vào đây để cất, bấm vào để đặt lại lên trang.
#[component]
pub(super) fn Tray() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.arrange.get() && s.view.get() == Area::Main && (s.phone || s.adding.with(Option::is_none)));
    let (_, tray) = walls(s);
    let none = calc(move || tray.with(Vec::is_empty));
    let over = s.over_tray;
    let at = if s.phone {
        "left: -2px; right: -2px; bottom: 0; padding: 10px 16px 12px; border-bottom-width: 0; border-radius: 22px 22px 0 0; flex-direction: column; gap: 4px; animation: bz-up .22s ease"
    } else {
        "left: 26px; right: 26px; bottom: 18px; min-height: 84px; padding: 9px 20px 12px; border-bottom-width: 7px; border-radius: 22px; align-items: center; gap: 20px; animation: bz-rise .2s ease"
    };
    view! {
        <Show when=yes!(on)>
            <section data-tray data-over=at!(over) aria-label=t!("Khối đang cất") style=format!("position: absolute; z-index: 5; box-sizing: border-box; border: 2px solid var(--line-2); {at}; background: var(--paper); display: flex")>
                <h2 style="flex: none; margin: 0; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                    {t!("Khối đang cất")}
                </h2>
                <div style="flex: 1; min-width: 0; min-height: 56px; display: flex; flex-wrap: wrap; align-items: center; gap: 10px">
                    <Each list=tray key=|_, b| b.block.id.clone() let:b>
                        <BlockChip title=sig!(b.title) icon=calc(move || b.with(|b| b.icon.to_owned())) hue=calc(move || b.with(|b| b.hue.as_str()))
                            on_press=move |_| s.show_block(b.with_untracked(|b| b.block.id.clone()))
                            on_grab=move |e| s.grab_block(b.get_untracked(), e) />
                    </Each>
                    <Show when=yes!(none)>
                        <span style="font-size: 16px; color: var(--ink-2)">
                            {t!("Kéo khối nào chưa cần xuống đây.")}
                        </span>
                    </Show>
                </div>
            </section>
        </Show>
    }
}

#[component]
pub(super) fn Ghost() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.drag.with(Option::is_some));
    let look = Memo::new(move |_| s.drag.with(|d| d.as_ref().map(|d| (d.title.clone(), d.icon.to_owned(), d.hue.as_str())).unwrap_or_default()));
    view! {
        <Show when=yes!(on)>
            <div aria-hidden="true" style=move || { let (x, y) = s.drag_at.get(); format!("position: absolute; left: 0; top: 0; z-index: 60; pointer-events: none; transform: translate({}px, {}px)", x - 30.0, y - 32.0) }>
                <div style="width: max-content; rotate: -3deg; filter: drop-shadow(0 10px 12px rgba(35, 40, 74, .22))">
                    <BlockChip title=calc(move || look.get().0) icon=calc(move || look.get().1) hue=calc(move || look.get().2) />
                </div>
            </div>
        </Show>
    }
}
