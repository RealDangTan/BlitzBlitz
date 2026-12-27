//! Góc nóng và thanh widget.

use super::isle::PetGame;
use super::more::InBar;
use super::order::BarCard;
use super::pins::{habit_dots, is_pinned, pomo_task, stowed, today_rows};
use super::pomo::{Host, Panel, PomoPanel};
use super::place::corner_look;
use super::rows::date_text;
use super::state::{State, Thing};
use super::Feed;
use crate::prelude::*;
use blitz_core::wire::{Go, WidgetKind};
use wasm_bindgen::JsCast;

/// Góc màn hình: giữ chuột ở đây thì một phần tư vòng tròn xanh lớn dần, rồi thanh mở ra.
#[component]
pub fn HotCorner() -> impl IntoView {
    let s = State::here();
    let dwell = s.dwell;
    let on = calc(move || s.app.local.with(|l| l.bar.on && (l.bar.all_screens || s.stage.get().primary)));
    let corner = calc(move || corner_look(s.app.local.with(|l| l.bar.corner)));
    let look = calc(move || {
        let show = if s.open.get() { "display: none" } else { "cursor: pointer" };
        format!("position: absolute; {}; width: 30px; height: 30px; z-index: 30; {show}", corner.get().0)
    });
    let grow = calc(move || {
        let (at, round, from) = corner.get();
        let wait = s.app.local.with(|l| l.bar.wait).max(0) as f64 / 1000.0;
        format!("position: absolute; {at}; width: 58px; height: 58px; border-radius: {round}; background: #2560f0; transform-origin: {from}; animation: wg-corner {wait}s ease-out both")
    });
    let open_now = move |e: ev::PointerEvent| {
        e.stop_propagation();
        s.show(true);
    };
    view! {
        <Show when=yes!(on)>
            <div aria-hidden="true" on:pointerdown=open_now style=look>
                <Show when=yes!(dwell)>
                    <span style=grow />
                </Show>
            </div>
        </Show>
    }
}

#[component]
pub fn BarHost() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let p = f.pomo;
    let right = calc(move || s.app.local.with(|l| l.bar.corner.is_right()));
    let look = calc(move || {
        let (side, away) = if right.get() { ("right", "104%") } else { ("left", "-104%") };
        let slide = if s.open.get() {
            "transform: none; visibility: visible; transition: transform .3s cubic-bezier(.2,.9,.3,1)".to_owned()
        } else {
            format!("transform: translateX({away}); visibility: hidden; transition: transform .22s ease-in, visibility 0s .22s")
        };
        format!("position: absolute; {side}: 0; top: 0; bottom: 0; width: 344px; z-index: 40; {slide}")
    });
    let date = s.app.memo(|_, clock| date_text(clock));
    let keep = calc(move || s.app.local.with(|l| l.bar.keep));

    let pinned = move |kind: WidgetKind| is_pinned(s, kind);
    let pin = move |kind: WidgetKind| move |_: ev::MouseEvent| s.toggle_pin(kind);
    let take = move |kind: WidgetKind| move |e: ev::PointerEvent| s.lift(Thing::Widget(kind), true, e);
    let list = Memo::new(move |_| {
        s.app.local.with(|l| {
            let mine = |kind: &WidgetKind| {
                let w = l.widget(*kind);
                w.on && w.bar
            };
            l.bar.line().into_iter().filter(mine).collect::<Vec<_>>()
        })
    });

    let resting = s.app.memo(|d, _| d.pomo_now().is_some_and(|p| !p.kind.is_work()));
    // Cho chơi lúc nào cũng được thì trò chơi nằm sẵn trong thanh. Còn không thì chỉ có trong giờ nghỉ, khi bấm mời.
    let game = Memo::new(move |_| {
        let w = s.widget(WidgetKind::Game);
        w.on && w.bar && if w.options.rest_only { resting.get() && s.game.get() } else { !s.no_game.get() }
    });
    let gaming = calc(move || game.get() || !s.widget(WidgetKind::Game).on);
    Effect::new(move |_| {
        if !resting.get() {
            s.game.set(false);
        }
        if !s.open.get() {
            s.no_game.set(false);
        }
    });
    Effect::new(move |was: Option<bool>| {
        let now = s.game.get();
        if now {
            // Mở sẵn cùng lúc với thanh thì đợi thanh trượt xong.
            s.later("peek", if was.is_none() { 700 } else { 40 }, move || peek(s, &format!("[data-widget=\"{}\"]", t!("Zét nhảy"))));
        }
        now
    });
    let play = move |_: ev::MouseEvent| {
        s.no_game.set(false);
        s.game.set(true);
    };
    let quit = move |_: ev::MouseEvent| {
        s.game.set(false);
        s.no_game.set(true);
    };
    let sound = calc(move || s.widget(WidgetKind::Game).options.sound);
    let task = pomo_task(s, f);

    let opened = move |panel: Panel| calc(move || s.panel.get() == Some((Host::Bar, panel)));
    let (picking, more) = (opened(Panel::Tasks), opened(Panel::More));
    let card = move |kind: WidgetKind| match kind {
        WidgetKind::Isle => view! { <PetGame pinned=pinned(kind) on_pin=pin(kind) on_grab=take(kind) /> }.into_any(),
        WidgetKind::Today => view! {
            <TodayWidget tasks=today_rows(s, f.tasks) pinned=pinned(kind) value=s.text on_text=On::from(move |t| s.text.set(t))
                on_key=move |e| s.add(s.text, e) on_pin=pin(kind) on_grab=take(kind) />
        }
        .into_any(),
        WidgetKind::Pomo => view! {
            <PomoWidget mode=sig!(p.mode) on=sig!(p.on) clock=sig!(p.clock) value=sig!(p.value) task=task round=sig!(p.round)
                gaming=gaming pinned=pinned(kind) on_play=move |_| s.play() on_rest=move |_| s.next_round() on_work=move |_| s.next_round()
                on_task=move |_| s.toggle_panel(Host::Bar, Panel::Tasks) on_more=move |_| s.toggle_panel(Host::Bar, Panel::More)
                picking=picking more=more on_game=play on_pin=pin(kind) on_grab=take(kind)>
                <PomoPanel host=Host::Bar room=f64::MAX />
            </PomoWidget>
        }
        .into_any(),
        WidgetKind::Game => view! {
            <Show when=yes!(game)>
                <JumpGame on_close=quit sound=sound on_grab=take(kind) />
            </Show>
        }
        .into_any(),
        WidgetKind::Habit => view! { <HabitWidget habits=habit_dots(s, f.habits) pinned=pinned(kind) on_pin=pin(kind) on_grab=take(kind) /> }.into_any(),
        WidgetKind::Note => view! { <NoteTray notes=stowed(s) on_add=move |_| s.new_note() on_grab=take(kind) /> }.into_any(),
        other => view! { <InBar kind=other /> }.into_any(),
    };
    view! {
        <div data-bar-host node_ref=s.bar style=look>
            <WidgetBar date=date right=right keep=keep on_keep=move |_| s.app.set_local(|l| l.bar.keep = !l.bar.keep) on_settings=move |_| s.open_main(Go::Settings("widget".into()))>
                <Each list=list key=|_, kind| *kind let:kind>
                    {
                        let kind = kind.get_untracked();
                        view! { <BarCard kind=kind>{card(kind)}</BarCard> }
                    }
                </Each>
            </WidgetBar>
        </div>
    }
}

/// Cuộn thanh cho thấy trọn một thứ vừa mở ra.
pub(super) fn peek(s: State, what: &str) {
    let Some(bar) = s.bar.get_untracked() else { return };
    let Some(it) = bar.query_selector(what).ok().flatten() else { return };
    let Some(list) = it.closest("[data-scroll]").ok().flatten().and_then(|l| l.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let over = it.get_bounding_client_rect().bottom() - list.get_bounding_client_rect().bottom() + 14.0;
    if over > 0.0 {
        list.set_scroll_top(list.scroll_top() + over.round() as i32);
    }
}
