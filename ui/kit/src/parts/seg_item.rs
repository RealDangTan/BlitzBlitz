//! Từ SegItem.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SegItem(
    #[prop(into, default = "Pinterest".into())] label: Signal<String>,
    #[prop(into, default = "layout-dashboard".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, default = 18.0.into())] pad: Signal<f64>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] fill: Signal<bool>,
) -> impl IntoView {
    let has_icon = calc(move || !icon.with(String::is_empty));
    let icon_off = calc(move || has_icon.get() && !on.get());
    let icon_on = calc(move || has_icon.get() && on.get());
    let text_off = calc(move || !has_icon.get() && !on.get());
    let text_on = calc(move || !has_icon.get() && on.get());
    let high = calc(move || if fill.get() { 40 } else { 44 });
    let wide = calc(move || if fill.get() { "100%" } else { "52px" });
    let full = calc(move || if fill.get() { "100%" } else { "auto" });
    view! {
        <div>
            <div data-hue=at!(hue)>
                <Show when=yes!(icon_off)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-pressed="false" title=at!(label) style=css!("box-sizing: border-box; background: transparent; border: 2px solid transparent; border-bottom: 4px solid transparent; border-radius: 12px; height: {}px; width: {}; padding: 0; display: flex; align-items: center; justify-content: center; font: 800 16px Nunito, sans-serif; color: var(--ink-2); cursor: pointer", high, wide)>
                        <Icon icon=icon size=24.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                    </button>
                </Show>
                <Show when=yes!(icon_on)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-pressed="true" title=at!(label) style=css!("box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 12px; height: {}px; width: {}; padding: 0; display: flex; align-items: center; justify-content: center; font: 800 16px Nunito, sans-serif; color: var(--hink); cursor: pointer", high, wide)>
                        <Icon icon=icon size=24.0 fill="#ffffff" stroke="var(--hink)" w=2.3 />
                    </button>
                </Show>
                <Show when=yes!(text_off)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-pressed="false" title=at!(label) style=css!("box-sizing: border-box; background: transparent; border: 2px solid transparent; border-bottom: 4px solid transparent; border-radius: 12px; height: {}px; width: {}; padding: 0 {}px; display: flex; align-items: center; justify-content: center; font: 800 16px Nunito, sans-serif; color: var(--ink-2); cursor: pointer", high, full, pad)>
                        <span>{txt!(label)}</span>
                    </button>
                </Show>
                <Show when=yes!(text_on)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(label) aria-pressed="true" title=at!(label) style=css!("box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 12px; height: {}px; width: {}; padding: 0 {}px; display: flex; align-items: center; justify-content: center; font: 800 16px Nunito, sans-serif; color: var(--hink); cursor: pointer", high, full, pad)>
                        <span>{txt!(label)}</span>
                    </button>
                </Show>
            </div>
        </div>
    }
}
