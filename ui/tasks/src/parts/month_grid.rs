//! Từ MonthGrid.dc.html của bản vẽ.
use super::cal::{Bar, Cell, Week, dm, weekday_name, weeks};
use crate::prelude::*;
use blitz_core::fmt::weekday_short;
use blitz_core::time::weekday;
use chrono::Datelike;

/// Một tuần, kèm việc nó có phải tuần đầu hay không.
#[derive(Clone, PartialEq)]
struct Row {
    week: Week,
    first: bool,
}

/// Vạch ngăn với ô bên trái.
fn rule(d: Signal<Cell>) -> &'static str {
    if d.with(|d| weekday(d.day)) > 0 { "; border-left: 2px solid var(--line)" } else { "" }
}

#[component]
pub fn MonthGrid(
    /// Ngày bất kỳ trong tháng đang xem.
    #[prop(into)]
    month: Signal<Day>,
    #[prop(into)] today: Signal<Day>,
    #[prop(into)] tasks: Signal<Vec<CalLine>>,
    /// Chỗ thả đang ở dưới tay, đúng chữ trong `data-drop`.
    #[prop(into, optional)]
    over: Signal<String>,
    #[prop(into, default = 3.into())] rows: Signal<usize>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Ngày đang chọn, trên điện thoại.
    #[prop(into, optional)]
    picked: Signal<Option<Day>>,
    /// Bấm vào ô ngày.
    #[prop(into, optional)]
    on_day: On<Day>,
    /// Bấm vào số ngày, để sang lịch ngày.
    #[prop(into, optional)]
    on_date: On<Day>,
    /// Bấm "+3".
    #[prop(into, optional)]
    on_more: On<(Day, ev::MouseEvent)>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_grab: On<(Id, ev::PointerEvent)>,
    #[prop(into, optional)] on_pull: On<(Id, Edge, ev::PointerEvent)>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let names = calc(move || {
        let (month, today) = (month.get(), today.get());
        let here = (month.year(), month.month()) == (today.year(), today.month());
        (0..7_u8).map(|i| (weekday_short(i), if here && i == weekday(today) { "var(--blue)" } else { "var(--ink-2)" })).collect::<Vec<_>>()
    });
    let weeks = Memo::new(move |_| tasks.with(|t| weeks(month.get(), today.get(), t, rows.get())));
    let tops = calc(move || weeks.with(|w| w.iter().cloned().enumerate().map(|(i, week)| Row { week, first: i == 0 }).collect::<Vec<_>>()));
    let least = calc(move || 33 + weeks.with(Vec::len) * 120);
    let hot = RwSignal::new(None::<i64>);
    let is_over = move |n: i64| over.with(|o| o.strip_prefix("day:").and_then(|o| o.parse().ok()) == Some(n));
    let look = move |d: Signal<Cell>| {
        calc(move || {
            let (n, out, now) = d.with(|d| (d.n, d.out, d.n == 0));
            let bg = if now { "var(--pick)" } else if out { "var(--soft)" } else { "var(--paper)" };
            let ring = if is_over(n) { "; box-shadow: inset 0 0 0 4px var(--blue)" } else if now { "; box-shadow: inset 0 0 0 3px var(--ring)" } else { "" };
            format!("background: {bg}{}{ring}", rule(d))
        })
    };
    let mine = move |d: Signal<Cell>| calc(move || picked.get() == Some(d.with(|d| d.day)));
    let cell = move |d: Signal<Cell>| {
        calc(move || {
            let (n, out, mine) = (d.with(|d| d.n), d.with(|d| d.out), mine(d).get());
            let bg = if mine { "var(--pick)" } else if out { "var(--soft)" } else { "var(--paper)" };
            let ring = if is_over(n) { "; box-shadow: inset 0 0 0 4px var(--blue)" } else if mine { "; box-shadow: inset 0 0 0 3px var(--ring)" } else { "" };
            format!("background: {bg}{}{ring}", rule(d))
        })
    };
    let num = |d: Signal<Cell>| {
        calc(move || d.with(|d| match (d.n == 0, d.out) {
            (true, _) => "background: #2560f0; color: #ffffff",
            (_, true) => "color: var(--ink-3)",
            _ => "color: var(--ink)",
        }))
    };
    let text = |d: Signal<Cell>| d.with(|d| format!("{} {}", weekday_name(d.day), dm(d.day)));
    let tell = move |d: Signal<Cell>| {
        let load = match d.with(|d| d.load) {
            0 => t!("chưa có việc").to_owned(),
            n => t!("{n} việc", n),
        };
        format!("{}{}, {load}", text(d), if d.with(|d| d.n == 0) { t!(", hôm nay") } else { "" })
    };
    let day = |d: Signal<Cell>| d.with_untracked(|d| d.day);
    let hint = move |d: Signal<Cell>| hot.get() == Some(d.with(|d| d.n)) && d.with(|d| d.more == 0);
    let place = |b: Signal<Bar>| b.with(|b| {
        let (right, left) = (if b.after { 0 } else { 5 }, if b.before { 0 } else { 7 });
        format!("grid-column: {} / {}; grid-row: {}; padding: 0 {right}px 0 {left}px", b.from + 1, b.to + 2, b.row + 1)
    });
    let line = |b: Signal<Bar>| b.with(|b| {
        let (right, left) = (if b.after { 0 } else { 6 }, if b.before { 0 } else { 7 });
        let (l, r) = (if b.before { 0 } else { 3 }, if b.after { 0 } else { 3 });
        let face = if b.line.due { "background: var(--paper); box-shadow: inset 0 0 0 2px var(--edge)" } else { "background: var(--face)" };
        format!("grid-column: {} / {}; grid-row: {}; margin: 0 {right}px 0 {left}px; {face}; border-radius: {l}px {r}px {r}px {l}px", b.from + 1, b.to + 2, b.row + 1)
    });
    let grab_on = move |b: Signal<Bar>| move |e: ev::PointerEvent| {
        if let Some(id) = b.with_untracked(|b| b.line.movable().then(|| b.line.id.clone())) {
            on_grab.call((id, e));
        }
    };
    let edge = move |b: Signal<Bar>, edge: Edge| move |e: ev::PointerEvent| on_pull.call((b.with_untracked(|b| b.line.id.clone()), edge, e));
    let open = move |b: Signal<Bar>| move |_: ev::MouseEvent| on_open.call(b.with_untracked(|b| b.line.id.clone()));
    let can_pull = move |b: &Bar| on_pull.is_set() && b.line.movable();
    view! {
        <div>
            <style>"[data-num]:hover>span{box-shadow:inset 0 0 0 2px var(--blue)}"</style>
            <Show when=yes!(desk)>
                <div style=css!("width: 100%; height: 100%; min-height: {}px; display: flex; flex-direction: column", least)>
                    <div style="flex: none; height: 28px; padding: 0 2px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr))">
                        <Each list=names key=|i, _| i let:d>
                            {let ink = calc(move || d.get().1);
                            view! {
                            <span style=css!("padding-left: 10px; font-size: 14px; line-height: 22px; font-weight: 800; color: {}", ink)>
                                <span>{move || d.get().0}</span>
                            </span>
                            }}
                        </Each>
                    </div>
                    <div style="flex: 1; min-height: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 20px; overflow: hidden; display: flex; flex-direction: column">
                        <Each list=tops key=|i, _| i let:x>
                            {let (w, top) = (sig!(x.week), calc(move || if x.with(|x| x.first) { "" } else { "border-top: 2px solid var(--line)" }));
                            view! {
                            <div style=css!("position: relative; flex: 1 1 0; min-height: 0; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); {}", top)>
                                <Each list=sig!(w.days) key=|i, _| i let:d>
                                    {let (face, ink) = (look(d), num(d));
                                    view! {
                                    <div data-drop=move || format!("day:{}", d.with(|d| d.n)) on:pointerenter=move |_| hot.set(Some(d.with_untracked(|d| d.n))) on:pointerleave=move |_| hot.set(None) style=css!("position: relative; min-width: 0; {}", face)>
                                        <button type="button" data-cover aria-label=move || t!("Thêm task {}", text(d)) on:click=move |_| on_day.call(day(d)) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: transparent; cursor: pointer" />
                                        <button type="button" data-num aria-label=move || t!("Xem {}", text(d)) title=move || t!("Xem {}", text(d)) on:click=move |_| on_date.call(day(d)) style="position: absolute; left: 2px; top: 2px; min-width: 34px; height: 34px; padding: 3px; border: 0; background: transparent; cursor: pointer">
                                            <span style=css!("display: block; min-width: 28px; height: 28px; box-sizing: border-box; border-radius: 14px; text-align: center; font: 800 15px/28px Nunito, sans-serif; {}", ink)>
                                                <span>{move || d.with(|d| d.day.day())}</span>
                                            </span>
                                        </button>
                                        <Show when=yes!(d.more)>
                                            <button type="button" on:click=move |e| on_more.call((day(d), e)) aria-label=move || t!("Xem hết việc {}", text(d)) style="position: absolute; right: 2px; top: 2px; height: 34px; padding: 0 4px; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                                                <span style="padding: 3px 7px; border-radius: 9px; background: var(--slab); color: #ffffff; font: 800 13px/1.25 Nunito, sans-serif">
                                                    <span>{move || format!("+{}", d.with(|d| d.more))}</span>
                                                </span>
                                            </button>
                                        </Show>
                                        <Show when=move || hint(d)>
                                            <span aria-hidden="true" style="position: absolute; right: 7px; bottom: 6px; pointer-events: none">
                                                <Icon icon="plus" size=18.0 fill="none" stroke="var(--blue)" w=3.2 />
                                            </span>
                                        </Show>
                                    </div>
                                    }}
                                </Each>
                                <div style="position: absolute; left: 0; right: 0; top: 36px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-auto-rows: 25px; row-gap: 3px; pointer-events: none">
                                    <Each list=sig!(w.bars) key=|_, b| b.line.key() let:b>
                                        <div data-task=at!(b.line.id) data-pull=move || on_pull.is_set().then(|| b.with(|b| b.line.pulled).to_string()) style=move || format!("position: relative; min-width: 0; pointer-events: auto; {}", place(b))>
                                            <CalendarBar title=sig!(b.line.title) tip=sig!(b.line.tip) hue=sig!(b.line.hue) long=calc(move || b.with(|b| b.line.long())) before=sig!(b.before) after=sig!(b.after) due=sig!(b.line.due) icon=sig!(b.line.icon) done=sig!(b.line.done) selected=sig!(b.line.selected) lifted=sig!(b.line.lifted) on_open=open(b) on_grab=grab_on(b) />
                                            <Show when=move || b.with(|b| can_pull(b) && !b.before)>
                                                <div data-edge="left" aria-hidden="true" on:pointerdown=edge(b, Edge::Left) on:click=open(b) />
                                            </Show>
                                            <Show when=move || b.with(|b| can_pull(b) && !b.after)>
                                                <div data-edge="right" aria-hidden="true" on:pointerdown=edge(b, Edge::Right) on:click=open(b) />
                                            </Show>
                                        </div>
                                    </Each>
                                </div>
                            </div>
                            }}
                        </Each>
                    </div>
                </div>
            </Show>
            <Show when=yes!(phone)>
                <div style="width: 100%">
                    <div style="height: 24px; padding: 0 2px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr))">
                        <Each list=names key=|i, _| i let:d>
                            {let ink = calc(move || d.get().1);
                            view! {
                            <span style=css!("padding-left: 9px; font-size: 13px; line-height: 20px; font-weight: 800; color: {}", ink)>
                                <span>{move || d.get().0}</span>
                            </span>
                            }}
                        </Each>
                    </div>
                    <div style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 18px; overflow: hidden">
                        <Each list=tops key=|i, _| i let:x>
                            {let (w, top) = (sig!(x.week), calc(move || if x.with(|x| x.first) { "" } else { "border-top: 2px solid var(--line)" }));
                            view! {
                            <div style=css!("position: relative; height: clamp(51px, 8.9cqh, 58px); display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); {}", top)>
                                <Each list=sig!(w.days) key=|i, _| i let:d>
                                    {let (face, ink, on) = (cell(d), num(d), mine(d));
                                    view! {
                                    <button type="button" data-cover data-day=at!(d.n) data-drop=move || format!("day:{}", d.with(|d| d.n)) aria-label=move || tell(d) aria-pressed=at!(on) on:click=move |_| on_day.call(day(d)) style=css!("position: relative; min-width: 0; padding: 0; border: 0; {}; cursor: pointer", face)>
                                        <span style=css!("position: absolute; left: 2px; top: 2px; min-width: 27px; height: 27px; box-sizing: border-box; border-radius: 14px; text-align: center; font: 800 15px/27px Nunito, sans-serif; {}", ink)>
                                            <span>{move || d.with(|d| d.day.day())}</span>
                                        </span>
                                        <Show when=yes!(d.more)>
                                            <span style="position: absolute; right: 3px; top: 7px; font: 800 13px/18px Nunito, sans-serif; color: var(--ink-2)">
                                                <span>{move || format!("+{}", d.with(|d| d.more))}</span>
                                            </span>
                                        </Show>
                                    </button>
                                    }}
                                </Each>
                                <div aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 31px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-auto-rows: 5px; row-gap: 2px; pointer-events: none">
                                    <Each list=sig!(w.bars) key=|_, b| b.line.key() let:b>
                                        <span data-hue=at!(b.line.hue) style=move || line(b) />
                                    </Each>
                                </div>
                            </div>
                            }}
                        </Each>
                    </div>
                </div>
            </Show>
        </div>
    }
}
