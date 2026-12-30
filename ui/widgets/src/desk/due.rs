//! Thẻ nhắc trên desktop: một pop-up nhỏ nảy lên ở góc phải dưới, không kèm Zét. Cầm vào nó thì kéo đi đâu cũng được,
//! kể cả sang màn hình khác. Lời nhắc sau lại nảy lên ở góc. Lời nhắc của Habit thì là [`HabitPop`]: nhấn giữ bong bóng để
//! ghi, và kể nhật ký ngay trong đó.

use super::place::EDGE;
use super::state::{State, card_spot, point};
use super::zet::near;
use crate::prelude::*;
use ::parts::{HABIT_POP, HabitPop, ReminderCard};
use blitz_core::act::Later;
use blitz_core::remind::{Card, What};
use blitz_core::wire::{Adrift, Drift};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;

type Point = (f64, f64);

/// Thẻ của việc rộng bao nhiêu.
const WIDE: f64 = 300.0;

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
    let habit = c.with_untracked(|c| c.what == What::Habit);
    let wide = if habit { f64::from(HABIT_POP) } else { WIDE };
    let carried = RwSignal::new(None::<Point>);
    // Góc trên trái của thẻ, khi người dùng đang kéo hay đã kéo nó đi. Habit vừa ghi xong thì máy quên chỗ đã kéo tới, vì
    // lời nhắc đã hết hạn, nhưng thẻ còn đang ăn mừng thì vẫn đứng yên ở đó.
    let free = Memo::new(move |was: Option<&Option<Point>>| {
        let coming = || s.app.drift.with(|d| d.as_ref().filter(|d| d.what == Adrift::Card).map(|d| d.at));
        let kept = || s.app.local.with(|l| c.with(|c| card_spot(l, c)));
        let spot = || coming().or_else(kept).map(|p| s.stage.get().to_ui(p));
        let stay = || was.copied().flatten().filter(|_| s.app.won.with(Option::is_some));
        carried.get().or_else(spot).or_else(stay)
    });
    // Thẻ đã kéo nằm trong một cột cao hết màn, sau một khoảng đệm co lại được: thả sát đáy hay thẻ cao thêm thì khoảng
    // đệm ngắn đi, thẻ không lọt ra ngoài. Chưa kéo thì ở góc phải dưới, còn đang mở Inbox thì nằm cạnh khung đó.
    let look = calc(move || {
        let column = format!("position: absolute; top: 0; width: {wide}px; display: flex; flex-direction: column; pointer-events: none; z-index: 45");
        let place = match (free.get(), s.inbox_at()) {
            (Some((x, _)), _) => format!("{column}; bottom: 0; left: max(0px, min({x}px, calc(100% - {wide}px)))"),
            (None, Some((inbox, room))) => near(s, s.stage.get().next_to(inbox, room, wide), wide),
            (None, None) => format!("{column}; bottom: {}px; right: {EDGE}px; justify-content: flex-end", s.floor.get().max(0.0) + EDGE),
        };
        // Đang được kéo mà đã sang màn hình khác thì bên đó vẽ.
        if s.away.with(|a| *a == Some(Adrift::Card)) { format!("{place}; visibility: hidden") } else { place }
    });
    let room = calc(move || free.get().map_or_else(|| "display: none".to_owned(), |(_, y)| format!("flex: 0 1 {y}px")));
    let grab = move |e: ev::PointerEvent| {
        let target = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let inside = |what: &str| target.as_ref().and_then(|t| t.closest(what).ok().flatten());
        // Nút thì để bấm, trừ nút tên việc (`data-grab`): bấm thì mở, kéo thì dời thẻ. Ô nhật ký thì để gõ.
        if e.button() != 0 || inside("textarea").is_some() || (inside("button").is_some() && inside("[data-grab]").is_none()) {
            return;
        }
        let Some(card) = inside("[data-pop]") else { return };
        let r = card.get_bounding_client_rect();
        let (from, corner, tall) = (point(&e), (r.left(), r.top()), r.height());
        let key = c.with_untracked(|c| (c.id.clone(), c.at));
        s.moved.set_value(false);
        s.held.set(true);
        // Thả ra ở `p` thì thẻ đứng ở màn hình nào, chỗ nào trên đó, và đó có phải màn khác không. Thẻ đang ăn mừng thì chỉ
        // cửa sổ này có, nên nó ở lại đây.
        let to = move |p: Point| {
            let here = s.stage.get_untracked();
            let stays = s.app.won.with_untracked(Option::is_some);
            let (stage, p, away) = if stays { (here, p, false) } else { here.under(p) };
            let (x, y) = (corner.0 - from.0 + p.0, corner.1 - from.1 + p.1);
            let at = (x.min(stage.w() - wide).max(0.0), y.min(stage.h() - tall).max(0.0));
            (stage, at, away)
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
            let (stage, at, away) = to(p);
            carried.set(Some(at));
            s.drift(away.then(|| Drift { what: Adrift::Card, at: stage.to_real(at), tuck: None, tab: false }));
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
            let (stage, at, _) = to(p);
            s.app.set_local(|l| l.card_at = Some((key.0, key.1, stage.to_real(at))));
            carried.try_set(None);
            s.drift(None);
            s.rest_hand();
        });
    };
    let now = move || c.get_untracked();
    let open = On::from(move |_: ev::MouseEvent| {
        // Cú bấm mà trình duyệt gửi ngay sau khi thả thì không tính.
        if s.moved.get_value() {
            return;
        }
        let c = now();
        s.end_due(&c.id);
        s.open_main(c.go());
    });
    let later = On::from(move |to: Later| s.due_later(now(), to));
    let card = if habit { view! { <Habit c=c open=open later=later /> }.into_any() } else { view! { <Todo c=c open=open later=later /> }.into_any() };
    view! {
        <div style=look>
            <div style=room />
            <div class="hit" data-pop on:pointerdown=grab style="flex: none; pointer-events: auto; cursor: grab; animation: wg-rise .3s cubic-bezier(.2,.7,.3,1.4) both">
                {card}
            </div>
        </div>
    }
}

/// Thẻ của một Habit. Thẻ tự ăn mừng rồi, nên ghi xong không báo thêm câu nào ở góc.
#[component]
fn Habit(c: Signal<Card>, open: On, later: On<Later>) -> impl IntoView {
    let s = State::here();
    let h = HabitDue::new(s.app, c.get_untracked(), false);
    // Gõ nhật ký thì cửa sổ này đã mượn bàn phím của app đang dùng, xong thì trả lại.
    let typed = StoredValue::new(false);
    on_cleanup(move || {
        if typed.get_value() && bridge::is_native() {
            spawn_local(async {
                let _ = api::give_back().await;
            });
        }
    });
    let text = On::from(move |t: String| {
        typed.set_value(true);
        h.text.set(t);
    });
    view! {
        <HabitPop d=h.face line=sig!(c.line) step=h.step prize=h.prize feel=h.feel text=h.text more=sig!(c.more) keys=true
            on_hold=move |()| h.win() on_open=open on_close=move |_| h.close() on_later=later on_feel=On::from(move |n| h.feel.set(n)) on_text=text
            on_save=On::from(move |()| h.close()) on_skip=move |_| h.skip() />
    }
}

#[component]
fn Todo(c: Signal<Card>, open: On, later: On<Later>) -> impl IntoView {
    let s = State::here();
    let now = move || c.get_untracked();
    view! {
        <ReminderCard title=sig!(c.title) line=sig!(c.line) seen=calc(move || !c.with(|c| c.tick)) more=sig!(c.more) tail=0.0
            on_open=open on_done=move |_| s.due_done(&now()) on_close=move |_| s.end_due(&now().id) on_later=later />
    }
}
