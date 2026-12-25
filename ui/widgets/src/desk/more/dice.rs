//! Bốc một việc, bán trong Shop: chưa biết làm gì thì bốc đại một việc nhỏ.

use super::now::begin;
use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::focus;
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Dice;

#[component]
pub fn DicePin() -> impl IntoView {
    let s = State::here();
    let drawn = RwSignal::new(None::<Id>);
    let small = s.app.memo(|d, _| focus::small(d).into_iter().map(|t| t.id.clone()).collect::<Vec<_>>());
    // Việc đã làm xong hoặc đã đổi cỡ thì lá bài úp lại.
    let got = s.app.memo(move |d, _| {
        let t = drawn.get().filter(|id| small.with(|l| l.contains(id))).and_then(|id| d.tasks.get(&id))?;
        Some((t.title.clone(), t.effort.label()))
    });
    let has = calc(move || got.with(Option::is_some));
    let blank = calc(move || !has.get() && !small.with(Vec::is_empty));
    let none = calc(move || !has.get() && small.with(Vec::is_empty));
    let more = calc(move || has.get() && small.with(|l| l.len() > 1));
    let title = calc(move || got.with(|g| g.as_ref().map(|g| g.0.clone()).unwrap_or_default()));
    let long = calc(move || got.with(|g| g.as_ref().map_or("", |g| g.1)));
    let draw = move |_: ev::MouseEvent| {
        let old = drawn.get_untracked();
        let rest: Vec<Id> = small.with_untracked(|l| l.iter().filter(|id| old.as_ref() != Some(*id)).cloned().collect());
        let i = (js_sys::Math::random() * rest.len() as f64) as usize;
        if let Some(id) = rest.into_iter().nth(i) {
            drawn.set(Some(id));
        }
    };
    let start = move |_: ev::MouseEvent| {
        if let Some(id) = drawn.get_untracked() {
            begin(s, id);
        }
    };
    let open = move |_: ev::MouseEvent| {
        if let Some(id) = drawn.get_untracked() {
            s.open_task(id);
        }
    };
    let brief = calc(|| Brief { text: t!("Chưa biết làm gì?").into(), ..Brief::of(KIND) });
    let head = s.head(KIND);
    let card = |hue: &'static str, turn: f64| {
        view! { <span aria-hidden="true" data-hue=hue style=format!("position: absolute; inset: 0; border: 2px solid var(--edge); border-radius: 18px; background: var(--face); transform: rotate({turn}deg)") /> }
    };
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="dices" hue="sky" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style="position: relative; width: 168px; height: 124px; margin: 8px auto 16px">
                    {card("coral", -9.0)}
                    {card("sky", 7.0)}
                    <div data-hue="yellow" aria-live="polite" style="position: absolute; inset: 0; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 7px; border-radius: 18px; background: var(--paper); overflow: hidden; transform: rotate(-2deg)">
                        <Show when=yes!(has)>
                            <button type="button" on:click=open style="width: 100%; height: 100%; padding: 10px 13px; border: 0; background: transparent; display: flex; flex-direction: column; justify-content: space-between; color: var(--ink); text-align: left; cursor: pointer; animation: bz-rise .18s ease">
                                <span style="display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; overflow: hidden; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 18px; line-height: 1.25; overflow-wrap: anywhere">
                                    {txt!(title)}
                                </span>
                                <span style="display: flex; align-items: center; gap: 6px; font: 800 14px/18px Nunito, sans-serif; color: var(--ink-2)">
                                    <Icon icon="clock" size=16.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                                    {txt!(long)}
                                </span>
                            </button>
                        </Show>
                        <Show when=yes!(blank)>
                            <button type="button" on:click=draw aria-label=t!("Bốc một việc") style="width: 100%; height: 100%; padding: 0; border: 0; background: transparent; color: var(--tink); font: 800 60px/1.15 'Baloo 2', Nunito, sans-serif; cursor: pointer">
                                "?"
                            </button>
                        </Show>
                        <Show when=yes!(none)>
                            <span style="height: 100%; padding: 0 12px; display: flex; align-items: center; justify-content: center; font: 800 18px/1.3 'Baloo 2', Nunito, sans-serif; color: var(--ink); text-align: center">
                                {t!("Hết việc nhỏ rồi")}
                            </span>
                        </Show>
                    </div>
                </div>
                <div style="display: flex; justify-content: center; flex-wrap: wrap; gap: 8px">
                    <Show when=yes!(blank)>
                        <Button label=t!("Bốc một việc") icon="dices" on_press=draw />
                    </Show>
                    <Show when=yes!(has)>
                        <Button label=t!("Làm luôn") icon="play" on_press=start />
                    </Show>
                    <Show when=yes!(more)>
                        <Button label=t!("Bốc lại") icon="dices" kind="soft" on_press=draw />
                    </Show>
                </div>
            </WidgetBox>
        </Pinned>
    }
}
