//! Tuần này, bán trong Shop: bảy ngày trên một hàng, bấm ngày nào thì xem việc ngày đó.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::glance::{self, MonthDay};
use blitz_core::time::weekday;
use blitz_core::wire::WidgetKind;
use blitz_core::{Task, fmt};

const KIND: WidgetKind = WidgetKind::Week;
/// Nhiều việc hơn thì danh sách tự cuộn, px. Vừa đúng bốn dòng.
const TALL: f64 = 176.0;

#[component]
pub fn WeekPin() -> impl IntoView {
    let s = State::here();
    // Trống là hôm nay, nên qua ngày mới thì tự sang theo. Sang tuần khác thì ngày đã chọn không còn ở đây nữa.
    let picked = RwSignal::new(None::<Day>);
    let today = s.app.memo(|_, clock| clock.today());
    let cells = s.app.memo(glance::week);
    let day = Memo::new(move |_| picked.get().filter(|d| cells.with(|l| l.iter().any(|c| c.day == *d))).unwrap_or_else(|| today.get()));
    let tasks = s.app.memo(move |d, clock| glance::on_day(d, clock, day.get()));
    let none = calc(move || tasks.with(Vec::is_empty));
    let none_text = calc(move || if day.get() < today.get() { t!("Ngày này thảnh thơi.") } else { t!("Chưa có việc nào.") });
    let brief = calc(move || {
        let n = cells.with(|l| l.iter().filter(|c| c.day >= today.get()).map(|c| c.tasks).sum::<usize>());
        match n {
            0 => Brief { text: t!("chưa có việc nào").into(), ..Brief::of(KIND) },
            n => Brief { value: t!("{n} việc", n), text: t!("từ nay tới cuối tuần").into(), short: n.to_string(), ..Brief::of(KIND) },
        }
    });
    let head = s.head(KIND);
    let cell = move |c: Signal<MonthDay>| {
        let on = calc(move || c.with(|c| c.day) == day.get());
        let now = calc(move || c.with(|c| c.day) == today.get());
        let bg = calc(move || if on.get() { "var(--face)" } else if now.get() { "var(--tint)" } else { "transparent" });
        let ink = calc(move || if on.get() { "var(--hink)" } else if now.get() { "var(--tink)" } else { "var(--ink-2)" });
        let dot = calc(move || if on.get() { "var(--hink)" } else { "var(--edge)" });
        let wide = calc(move || c.with(|c| c.busy()) * 6);
        let name = calc(move || fmt::weekday_short(weekday(c.with(|c| c.day))));
        let say = calc(move || {
            let (day, n) = c.with(|c| (c.day, c.tasks));
            let day = format!("{} {}", fmt::weekday_long(weekday(day)), c.with(|c| c.number));
            if n == 0 { day } else { format!("{day}, {}", t!("{n} việc", n)) }
        });
        let press = move |_: ev::MouseEvent| {
            let day = c.with_untracked(|c| c.day);
            picked.set(Some(day).filter(|d| *d != today.get_untracked()));
        };
        view! {
            <button type="button" on:click=press aria-label=at!(say) aria-pressed=at!(on) style=css!("flex: 1 1 0; min-width: 0; height: 72px; box-sizing: border-box; margin: 0; padding: 6px 0 0; border: 0; border-radius: 16px; background: {}; color: {}; display: flex; flex-direction: column; align-items: center; cursor: pointer", bg, ink)>
                <span style="font: 800 13px/17px Nunito, sans-serif">{txt!(name)}</span>
                <span style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 23px; line-height: 28px; font-variant-numeric: tabular-nums">
                    {txt!(c.number)}
                </span>
                <span style=css!("display: block; width: {}px; height: 6px; margin-top: 3px; border-radius: 3px; background: {}", wide, dot) />
            </button>
        }
    };
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="calendar-days" hue="coral" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div data-hue="sky" style="display: flex; gap: 2px">
                    <Each list=cells key=|_, c| c.day let:c>
                        {cell(c)}
                    </Each>
                </div>
                <div style=format!("margin-top: 8px; min-height: 44px; max-height: {TALL}px; overflow: hidden auto; scrollbar-width: thin")>
                    <Show when=yes!(none)>
                        <p style="margin: 0; padding: 11px 6px; font: 700 15px/22px Nunito, sans-serif; color: var(--ink-2)">{txt!(none_text)}</p>
                    </Show>
                    <Each list=tasks key=|_, t| t.id.clone() let:t>
                        <Line t=t />
                    </Each>
                </div>
            </WidgetBox>
        </Pinned>
    }
}

#[component]
fn Line(t: Signal<Task>) -> impl IntoView {
    let s = State::here();
    let done = calc(move || t.with(Task::is_done));
    let look = calc(move || if done.get() { "color: var(--ink-3); text-decoration: line-through" } else { "color: var(--ink)" });
    let id = move || t.with_untracked(|t| t.id.clone());
    view! {
        <div style="min-height: 44px; padding-left: 8px; display: flex; align-items: center; gap: 4px">
            <TaskCheck priority=calc(move || t.with(|t| t.priority.as_str())) done=done on_press=move |_| s.flip(&id()) />
            <button type="button" on:click=move |_| s.open_task(id()) style=css!("flex: 1; min-width: 0; min-height: 44px; padding: 6px 8px; border: 0; background: transparent; {}; font: 800 15px/20px Nunito, sans-serif; text-align: left; overflow-wrap: anywhere; cursor: pointer", look)>
                {txt!(t.title)}
            </button>
        </div>
    }
}
