//! Từ CalendarBar.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CalendarBar(
    #[prop(into, default = "Viết study case đặt bàn".into())] title: Signal<String>,
    #[prop(into, optional)] tip: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] long: Signal<bool>,
    #[prop(into, optional)] before: Signal<bool>,
    #[prop(into, optional)] after: Signal<bool>,
    #[prop(into, optional)] done: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    /// Mốc hạn chót.
    #[prop(into, optional)]
    due: Signal<bool>,
    /// Dấu của ghi chú hoặc đếm ngày. Có dấu thì thanh đậm, không nhạt như việc một ngày.
    #[prop(into, optional)]
    icon: Signal<String>,
    #[prop(into, default = 25.0.into())] high: Signal<f64>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let line = calc(move || high.get() - 3.0);
    let look = calc(move || {
        let face = match (due.get(), long.get() || !icon.with(String::is_empty)) {
            (true, _) => "background: var(--paper); box-shadow: inset 0 0 0 2px var(--light); border-bottom: 3px solid var(--light); color: var(--tink)",
            (_, true) => "background: var(--face); border-bottom: 3px solid var(--edge)",
            _ => "background: var(--tint); border-bottom: 3px solid var(--light); color: var(--tink)",
        };
        let (l, r) = (if before.get() { "0" } else { "9px" }, if after.get() { "0" } else { "9px" });
        let ring = if selected.get() { "; outline: 3px solid var(--blue); outline-offset: -1px" } else { "" };
        format!("{face}; border-radius: {l} {r} {r} {l}{ring}")
    });
    let strike = calc(move || if done.get() { "line-through" } else { "none" });
    view! {
        <div>
            <button type="button" data-grab data-hue=at!(hue) data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=fire!(on_open) title=at!(tip) style=css!("display: block; width: 100%; height: {}px; box-sizing: border-box; padding: 0 7px; border: 0; color: var(--hink); font: 700 13px/{}px Nunito, sans-serif; text-align: left; text-decoration: {}; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; cursor: pointer; {}", high, line, strike, look)>
                <Show when=yes!(due)>
                    <span aria-hidden="true" style="display: inline-block; vertical-align: -2px; margin-right: 4px">
                        <Icon icon="flag" size=13.0 fill="var(--fill)" stroke="var(--tink)" w=2.4 />
                    </span>
                </Show>
                <Show when=yes!(icon)>
                    <span aria-hidden="true" style="display: inline-block; vertical-align: -3px; margin-right: 4px">
                        <Icon icon=icon size=15.0 fill="#ffffff" stroke="var(--hink)" w=2.2 />
                    </span>
                </Show>
                <span>{txt!(title)}</span>
            </button>
        </div>
    }
}
