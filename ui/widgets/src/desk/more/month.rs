//! D17. Lịch tháng: ngày nào bận chừng nào, và thêm việc thẳng vào một ngày.

use super::super::{focus, rows};
use super::{Brief, Pinned, is_enter};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::glance::{self, MonthDay};
use blitz_core::time::add_months;
use blitz_core::wire::WidgetKind;
use blitz_core::{Plan, fmt};

const KIND: WidgetKind = WidgetKind::Month;

#[component]
pub fn MonthPin() -> impl IntoView {
    let s = State::here();
    // Ngày đang chọn, và tháng đang xem là tháng của ngày đó. Trống là hôm nay, nên qua ngày mới thì tự sang theo.
    let picked = RwSignal::new(None::<Day>);
    let today = s.app.memo(|_, clock| clock.today());
    let day = Memo::new(move |_| picked.get().unwrap_or_else(|| today.get()));
    let cells = s.app.memo(move |d, clock| glance::month(d, clock, day.get()));
    let names = s.app.memo(|d, _| {
        let first = if d.prefs().sunday_first { 6 } else { 0 };
        (first..first + 7).map(|i| fmt::weekday_short(i % 7)).collect::<Vec<_>>()
    });
    let title = calc(move || glance::month_title(day.get(), today.get()));
    let line = s.app.memo(move |d, clock| {
        let day = day.get();
        let n = cells.with(|l| l.iter().find(|c| c.day == day).map(|c| c.number)).unwrap_or_default();
        let what = glance::day_text(d, clock, day);
        t!("Ngày {n}: {what}", n, what)
    });
    let away = calc(move || day.get() != today.get());
    let shift = move |by: i32| move |_: ev::MouseEvent| picked.set(Some(add_months(day.get_untracked(), by)));
    // Bấm vào hôm nay thì quay về "theo hôm nay", để sáng mai lịch không kẹt ở ngày cũ.
    let pick = move |c: Signal<MonthDay>| {
        move |_: ev::MouseEvent| {
            let day = c.with_untracked(|c| c.day);
            picked.set(Some(day).filter(|d| *d != today.get_untracked()));
        }
    };

    let adding = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    // Ngày đã qua thì chỉ để xem lại.
    let ahead = calc(move || day.get() >= today.get());
    let add_label = calc(move || if ahead.get() { t!("Thêm việc vào ngày này") } else { "" }.to_owned());
    let open = calc(move || adding.get() && ahead.get());
    let head = s.head(KIND);
    let soon = head.timer("month", "month-bar");
    let toggle = move |_: ev::MouseEvent| {
        adding.update(|a| *a = !*a);
        s.later(soon, 30, move || {
            if let Some(el) = input.try_get_untracked().flatten() {
                focus(&el);
            }
        });
    };
    on_cleanup(move || s.stop(soon));
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" {
            // Esc chỉ đóng ô này.
            e.stop_propagation();
            adding.set(false);
            return;
        }
        let said = text.get_untracked();
        if !is_enter(&e) || said.trim().is_empty() {
            return;
        }
        e.prevent_default();
        text.set(String::new());
        let title = said.trim().to_owned();
        let draft = Draft { title: title.clone(), plan: Some(Plan::on(day.get_untracked())), ..Draft::default() };
        spawn_local(async move {
            match s.app.act(Action::Add(draft)).await {
                Ok(r) => s.app.say_undo(t!("Đã thêm “{title}”", title), r.batch),
                Err(e) => {
                    text.try_update(|t| {
                        if t.is_empty() {
                            *t = said;
                        }
                    });
                    s.app.say(e.0);
                }
            }
        });
    };
    let brief = s.app.memo(|_, clock| Brief { value: rows::date_text(clock), ..Brief::of(KIND) });
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=title icon="calendar" hue="sky" float=head.float pinned=head.pinned add_label=add_label on_add=toggle on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style="height: 34px; margin-bottom: 2px; display: flex; align-items: center; justify-content: space-between">
                    <IconButton icon="chevron-left" label=t!("Tháng trước") kind="plain" size=34.0 glyph=18.0 w=3.0 on_press=shift(-1) />
                    <Show when=yes!(away)>
                        <button type="button" on:click=move |_| picked.set(None) style="height: 34px; padding: 0 11px; border: 0; border-radius: 11px; background: transparent; font: 800 14px/20px Nunito, sans-serif; color: var(--blue); cursor: pointer">
                            <span>{t!("Về hôm nay")}</span>
                        </button>
                    </Show>
                    <IconButton icon="chevron-right" label=t!("Tháng sau") kind="plain" size=34.0 glyph=18.0 w=3.0 on_press=shift(1) />
                </div>
                <div style="display: grid; grid-template-columns: repeat(7, 1fr); row-gap: 3px; text-align: center">
                    <Each list=names key=|_, name| *name let:name>
                        <span style="font: 800 13px/22px Nunito, sans-serif; color: var(--ink-3)">
                            <span>{txt!(name)}</span>
                        </span>
                    </Each>
                    <Each list=cells key=|_, c| c.day let:c>
                        {
                        let on = calc(move || c.with(|c| c.day) == day.get());
                        let bg = calc(move || if on.get() { "var(--blue)" } else if c.with(|c| c.day) == today.get() { "var(--sky)" } else { "transparent" });
                        let ink = calc(move || if on.get() { "var(--paper)" } else if c.with(|c| c.inside) { "var(--ink)" } else { "var(--ink-4)" });
                        let dot = calc(move || if on.get() { "var(--paper)" } else { "var(--edge)" });
                        let wide = calc(move || c.with(|c| c.busy()) * 6);
                        let say = calc(move || {
                            let (n, many) = c.with(|c| (c.number, c.tasks));
                            let day = t!("Ngày {n}", n);
                            let n = many;
                            if n == 0 { day } else { format!("{day}, {}", t!("{n} việc", n)) }
                        });
                        view! {
                        <button type="button" on:click=pick(c) aria-label=at!(say) aria-pressed=at!(on) style=css!("margin: 0; padding: 0; height: 38px; border: 0; border-radius: 12px; background: {}; color: {}; text-align: center; font: 800 15px/20px Nunito, sans-serif; font-variant-numeric: tabular-nums; cursor: pointer", bg, ink)>
                            <span style="display: block">
                                <span>{txt!(c.number)}</span>
                            </span>
                            <span style=css!("display: block; width: {}px; height: 6px; margin: 1px auto 0; border-radius: 3px; background: {}", wide, dot) />
                        </button>
                        }
                        }
                    </Each>
                </div>
                <div role="status" style="margin-top: 9px; padding: 9px 13px; border-radius: 13px; background: var(--tint); font: 800 14px/20px Nunito, sans-serif; overflow-wrap: anywhere">
                    <span>{txt!(line)}</span>
                </div>
                <Show when=yes!(open)>
                    <input node_ref=input aria-label=t!("Thêm việc vào ngày này") placeholder=t!("Việc gì nào?") prop:value=txt!(text) on:input=move |e| text.set(event_target_value(&e)) on:keydown=key style="width: 100%; height: 44px; margin-top: 8px; box-sizing: border-box; padding: 0 13px; border: 2px dashed var(--line-2); border-radius: 13px; background: var(--paper); font: 700 15px/20px Nunito, sans-serif; color: var(--ink); animation: bz-drop .16s ease" />
                </Show>
            </WidgetBox>
        </Pinned>
    }
}
