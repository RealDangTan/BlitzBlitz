//! Từ CountBadge.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CountBadge(
    #[prop(into, default = "12".into())] n: Signal<String>,
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, optional)] pale: Signal<bool>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
) -> impl IntoView {
    let bg = calc(move || if on.get() { "var(--face)" } else if pale.get() { "var(--paper)" } else { "var(--soft)" });
    let ink = calc(move || if on.get() { "var(--hink)" } else { "var(--ink-2)" });
    view! {
        <div>
            <span data-hue=at!(hue) style="display: block; width: max-content">
                <span style=css!("display: block; min-width: 30px; box-sizing: border-box; padding: 4px 7px; border-radius: 9px; background: {}; color: {}; font-weight: 800; font-size: 14px; line-height: 1.2; text-align: center", bg, ink)>
                    <span>{txt!(n)}</span>
                </span>
            </span>
        </div>
    }
}
