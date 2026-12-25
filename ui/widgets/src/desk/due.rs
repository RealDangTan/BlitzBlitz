//! Thẻ nhắc trên desktop: một pop-up nhỏ nảy lên ở góc phải dưới, không kèm Zét. Cầm vào nó thì kéo đi đâu cũng được,
//! kể cả sang màn hình khác. Lời nhắc sau lại nảy lên ở góc.

use super::place::EDGE;
use super::state::{State, card_spot, point};
use super::zet::near;
use crate::prelude::*;
use ::parts::ReminderCard;
use blitz_core::act::Later;
use blitz_core::remind::Card;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

type Point = (f64, f64);

/// Thẻ rộng bao nhiêu, và cao chừng nào khi tên dài hai dòng.
const CARD: Point = (300.0, 150.0);

#[component]
pub fn DuePop() -> impl IntoView {
    let s = State::here();
    let cards = calc(move || s.card.get().into_iter().collect::<Vec<_>>());
    view! {
        <Each list=cards key=|_, c| (c.id.clone(), c.at) let:c>
            <Due c=c />
        </Each>
    }
}

#[component]
fn Due(#[prop(into)] c: Signal<Card>) -> impl IntoView {
    let s = State::here();
    let carried = RwSignal::new(None::<Point>);
    // Góc trên trái của thẻ, khi người dùng đang kéo hay đã kéo nó đi.
    let free = Memo::new(move |_| {
        carried.get().or_else(|| {
            let spot = s.app.local.with(|l| c.with(|c| card_spot(l, c)));
            spot.map(|p| s.stage.get().to_ui(p))
        })
    });
    // Thẻ đã kéo nằm trong một cột cao hết màn, sau một khoảng đệm co lại được: thả sát đáy hay thẻ cao thêm thì khoảng
    // đệm ngắn đi, thẻ không lọt ra ngoài. Chưa kéo thì ở góc phải dưới, còn đang mở Inbox thì nằm cạnh khung đó.
    let look = calc(move || {
        let column = format!("position: absolute; top: 0; width: {}px; display: flex; flex-direction: column; pointer-events: none; z-index: 45", CARD.0);
        match (free.get(), s.inbox_at()) {
            (Some((x, _)), _) => format!("{column}; bottom: 0; left: max(0px, min({x}px, calc(100% - {}px)))", CARD.0),
            (None, Some((inbox, wide))) => near(s, s.stage.get().next_to(inbox, wide, CARD.0), CARD.0),
            (None, None) => format!("{column}; bottom: {}px; right: {EDGE}px; justify-content: flex-end", s.floor.get().max(0.0) + EDGE),
        }
    });
    let room = calc(move || free.get().map_or_else(|| "display: none".to_owned(), |(_, y)| format!("flex: 0 1 {y}px")));
    let grab = move |e: ev::PointerEvent| {
        let target = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let inside = |what: &str| target.as_ref().and_then(|t| t.closest(what).ok().flatten());
        // Nút thì để bấm, trừ nút tên việc (`data-grab`): bấm thì mở, kéo thì dời thẻ.
        if e.button() != 0 || (inside("button").is_some() && inside("[data-grab]").is_none()) {
            return;
        }
        let Some(card) = inside("[data-pop]") else { return };
        let r = card.get_bounding_client_rect();
        let (from, corner, tall) = (point(&e), (r.left(), r.top()), r.height());
        let key = c.with_untracked(|c| (c.id.clone(), c.at));
        s.moved.set_value(false);
        s.held.set(true);
        let to = move |p: Point| {
            let stage = s.stage.get_untracked();
            ((corner.0 + p.0 - from.0).min(stage.w() - CARD.0).max(0.0), (corner.1 + p.1 - from.1).min(stage.h() - tall).max(0.0))
        };
        let last = Rc::new(Cell::new(from));
        let seen = last.clone();
        let go = move |v: ev::PointerEvent| {
            if s.gone() {
                return;
            }
            let p = point(&v);
            seen.set(p);
            if !s.moved.get_value() && (p.0 - from.0).hypot(p.1 - from.1) < 6.0 {
                return;
            }
            s.moved.set_value(true);
            carried.set(Some(to(p)));
        };
        Drag::start(go, move |v| {
            if s.gone() {
                return;
            }
            s.held.set(false);
            if !s.moved.get_value() {
                return;
            }
            // Bị hệ thống ngắt giữa chừng thì trình duyệt báo chuột ở (0, 0).
            let p = if v.type_() == "pointercancel" { last.get() } else { point(&v) };
            let spot = s.stage.get_untracked().drop_at(p, to(p), CARD.0);
            s.app.set_local(|l| l.card_at = Some((key.0, key.1, spot)));
            carried.try_set(None);
            s.rest_hand();
        });
    };
    let now = move || c.get_untracked();
    let open = move |_: ev::MouseEvent| {
        // Cú bấm mà trình duyệt gửi ngay sau khi thả thì không tính.
        if s.moved.get_value() {
            return;
        }
        let c = now();
        s.end_due(&c.id);
        s.open_main(c.go());
    };
    let later = On::from(move |to: Later| s.due_later(now(), to));
    let icon = calc(move || c.with(|c| c.icon.as_ref().map(|i| i.0.clone()).unwrap_or_default()));
    let hue = calc(move || c.with(|c| c.icon.as_ref().map_or("sky", |i| i.1.as_str())));
    view! {
        <div style=look>
            <div style=room />
            <div class="hit" data-pop on:pointerdown=grab style="flex: none; pointer-events: auto; cursor: grab; animation: wg-rise .3s cubic-bezier(.2,.7,.3,1.4) both">
                <ReminderCard title=sig!(c.title) line=sig!(c.line) icon=icon hue=hue seen=calc(move || !c.with(|c| c.tick)) more=sig!(c.more) tail=0.0
                    on_open=open on_done=move |_| s.due_done(&now()) on_close=move |_| s.end_due(&now().id) on_later=later />
            </div>
        </div>
    }
}
