//! Từ PeriodNav.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PeriodNav(
    #[prop(into, default = "Tháng 12".into())] title: Signal<String>,
    #[prop(into, default = t!("Lùi lại").into())] prev_label: Signal<String>,
    #[prop(into, default = t!("Tới").into())] next_label: Signal<String>,
    #[prop(into, optional)] no_prev: Signal<bool>,
    #[prop(into, optional)] no_next: Signal<bool>,
    #[prop(into, default = 116.0.into())] least: Signal<f64>,
    #[prop(into, default = 54.0.into())] high: Signal<f64>,
    #[prop(into, optional)] off: Signal<bool>,
    #[prop(into, optional)] on_prev: On,
    #[prop(into, optional)] on_next: On,
    #[prop(into, optional)] on_today: On,
) -> impl IntoView {
    let still = calc(move || !off.get());
    let low = calc(move || high.get() - 7.0);
    let dim_prev = calc(move || if no_prev.get() { 0.35 } else { 1.0 });
    let hit_prev = calc(move || if no_prev.get() { "none" } else { "auto" });
    let dim_next = calc(move || if no_next.get() { 0.35 } else { 1.0 });
    let hit_next = calc(move || if no_next.get() { "none" } else { "auto" });
    view! {
        <div>
            <div style=css!("width: max-content; height: {}px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; display: flex; align-items: center", high)>
                <span style=css!("opacity: {}; pointer-events: {}", dim_prev, hit_prev)>
                    <IconButton icon="chevron-left" label=prev_label kind="plain" size=44.0 glyph=20.0 w=3.2 on_press=on_prev />
                </span>
                <Show when=yes!(still)>
                    <span style=css!("min-width: {}px; text-align: center; font-size: 16px; font-weight: 800", least)>
                        <span>{txt!(title)}</span>
                    </span>
                </Show>
                <Show when=yes!(off)>
                    <button type="button" on:click=fire!(on_today) style=css!("min-width: {}px; height: {}px; padding: 0; border: 0; border-radius: 10px; background: transparent; color: var(--ink); text-align: center; font: 800 16px/20px Nunito, sans-serif; cursor: pointer", least, low)>
                        <span>{txt!(title)}</span>
                        <span style="display: block; font-size: 13px; line-height: 17px; color: var(--blue)">
                            {t!("Về hôm nay")}
                        </span>
                    </button>
                </Show>
                <span style=css!("opacity: {}; pointer-events: {}", dim_next, hit_next)>
                    <IconButton icon="chevron-right" label=next_label kind="plain" size=44.0 glyph=20.0 w=3.2 on_press=on_next />
                </span>
            </div>
        </div>
    }
}
